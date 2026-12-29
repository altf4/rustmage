use crate::support::*;
use rustmage_core::{CardName, cards::*, engine::*};

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    if let Some(action) = game.legal_actions().into_iter().find(|choice| {
        matches!(
            choice,
            Action::Activate { card: source, ability: ordinal, target: chosen, .. }
                if *source == card && *ordinal == ability && *chosen == target
        )
    }) {
        act(game, action);
        return;
    }
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn diviners_lockbox_reveals_after_naming_and_draws_three_on_a_match() {
    for player in [Player::P0, Player::P1] {
        let mut root = scenario(player);
        let lock = put(&mut root, player, "Diviner's Lockbox", Zone::Battlefield);
        let top = put(&mut root, player, "Shock", Zone::Library);
        root.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
        let mut upkeep = root.clone();
        upkeep.state.step = Step::Upkeep;
        assert!(!upkeep.legal_actions().iter().any(|choice| matches!(
            choice, Action::AnnounceActivate { card, .. } | Action::Activate { card, .. }
            if *card == lock
        )));
        activate(&mut root, lock, 0, None);
        assert!(root.object_view(lock).tapped);
        assert_eq!(root.state.players[player.index()].mana, [0; 6]);
        pass_pair(&mut root);
        assert!(
            matches!(root.state.pending, Pending::CardName { player: chooser, .. } if chooser == player)
        );
        assert!(root.observe(player.other()).last_library_reveal.is_none());
        for (name, matches) in [("Shock", true), ("Forest", false)] {
            let mut game = root.clone();
            let value = EntryChoiceValue::CardName(CardName::from_name(name).unwrap());
            act(&mut game, Action::ChooseEntryValue { value });
            assert_eq!(
                game.observe(player.other())
                    .last_library_reveal
                    .unwrap()
                    .revealed
                    .card,
                Card::Shock
            );
            assert_eq!(game.hand_count(player), if matches { 3 } else { 0 });
            assert_eq!(
                game.object_view(top).zone,
                if matches { Zone::Hand } else { Zone::Library }
            );
            assert_eq!(
                game.object_view(lock).zone,
                if matches {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}

#[test]
fn field_of_the_dead_counts_seven_different_lands_and_rechecks_on_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let field = put(&mut game, player, "Field of the Dead", Zone::Hand);
    let mut unique = 0;
    for name in [
        "Plains",
        "Island",
        "Swamp",
        "Mountain",
        "Forest",
        "Tranquil Cove",
        "Island",
    ] {
        let id = put(&mut game, player, name, Zone::Battlefield);
        if name == "Tranquil Cove" {
            unique = id;
        }
    }
    act(&mut game, Action::PlayLand { card: field });
    assert!(game.object_view(field).tapped);
    assert_eq!(game.state.stack.len(), 1);
    let mut below = game.clone();
    below.move_object(unique, Zone::Hand);
    settle(&mut below);
    assert_eq!(below.controlled_token_ids(player).count(), 0);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let zombie = game.object_view(tokens[0]);
    assert!(zombie.has_subtype("Zombie"));
    assert_eq!((zombie.power, zombie.toughness, zombie.colors), (2, 2, 4));
}

#[test]
fn scuttlemutt_taps_for_mana_or_sets_an_exact_nonempty_color_subset() {
    let player = Player::P1;
    let mut game = scenario(player);
    let mutt = put(&mut game, player, "Scuttlemutt", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut mana_branch = game.clone();
    act(
        &mut mana_branch,
        Action::ActivateMana {
            card: mutt,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 1, 0, 0, 0],
        },
    );
    assert_eq!(mana_branch.state.players[player.index()].mana[2], 9);
    assert!(mana_branch.object_view(mutt).tapped);

    activate(&mut game, mutt, 1, Some(Target::Card(victim)));
    assert!(game.object_view(mutt).tapped);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseResolutionColors { colors: 0 });
    act(&mut game, Action::ChooseResolutionColors { colors: 9 });
    assert_eq!(game.object_view(victim).colors, 9);
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.object_view(victim).colors, 16);
}

#[test]
fn steel_overseer_counts_only_its_controllers_artifact_creatures() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let overseer = put(&mut game, player, "Steel Overseer", Zone::Battlefield);
    let friendly = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let hostile = put(&mut game, opponent, "Gingerbrute", Zone::Battlefield);
    activate(&mut game, overseer, 0, None);
    assert!(game.object_view(overseer).tapped);
    settle(&mut game);
    for id in [overseer, friendly] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 1);
    }
    for id in [bow, bear, hostile] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
    }
}

#[test]
fn retributive_wand_damage_depends_on_its_activation_and_actual_departure() {
    let player = Player::P0;
    let victim = player.other();
    let mut root = scenario(player);
    let wand = put(&mut root, player, "Retributive Wand", Zone::Battlefield);
    for (zone, expected) in [(Zone::Exile, 19), (Zone::Graveyard, 14)] {
        let mut game = root.clone();
        activate(&mut game, wand, 0, Some(Target::Player(victim)));
        settle(&mut game);
        assert_eq!(game.state.players[victim.index()].life, 19);
        if zone == Zone::Graveyard {
            let spell = put(&mut game, player, "Disenchant", Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(wand)));
            pass_pair(&mut game);
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(victim),
                },
            );
            settle(&mut game);
        } else {
            game.move_object(wand, zone);
            settle(&mut game);
        }
        assert_eq!(game.object_view(wand).zone, zone);
        assert_eq!(game.state.players[victim.index()].life, expected);
    }
}

#[test]
fn printed_creature_stats_subtypes_and_keywords_survive_a_normal_cast() {
    let player = Player::P1;
    for (name, power, toughness, subtype, keywords) in [
        ("Air Elemental", 4, 4, "Elemental", Keywords::FLYING),
        (
            "Anvilwrought Raptor",
            2,
            1,
            "Bird",
            Keywords::FLYING.union(Keywords::FIRST_STRIKE),
        ),
        ("Barony Vampire", 3, 2, "Vampire", Keywords::NONE),
        ("Bartizan Bats", 3, 1, "Bat", Keywords::FLYING),
        ("Bogstomper", 6, 5, "Beast", Keywords::NONE),
        ("Goblin Assailant", 2, 2, "Goblin", Keywords::NONE),
        ("Nimble Birdsticker", 2, 3, "Goblin", Keywords::REACH),
        ("Siege Mastodon", 3, 5, "Elephant", Keywords::NONE),
        ("Snapping Drake", 3, 2, "Drake", Keywords::FLYING),
        ("Stone Golem", 4, 4, "Golem", Keywords::NONE),
        (
            "Vampire of the Dire Moon",
            1,
            1,
            "Vampire",
            Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        ),
        (
            "Volcanic Dragon",
            4,
            4,
            "Dragon",
            Keywords::FLYING.union(Keywords::HASTE),
        ),
        ("Vorstclaw", 7, 7, "Elemental", Keywords::NONE),
        ("Yoked Ox", 0, 4, "Ox", Keywords::NONE),
    ] {
        let mut game = scenario(player);
        let id = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, id, None);
        settle(&mut game);
        let entered = game.object_view(id);
        assert_eq!(entered.zone, Zone::Battlefield, "{name}");
        assert_eq!(
            (entered.power, entered.toughness),
            (power, toughness),
            "{name}"
        );
        assert!(entered.has_subtype(subtype), "{name}");
        assert_eq!(game.keywords(id), keywords, "{name}");
    }
}

#[test]
fn grafdiggers_cage_stops_graveyard_creature_entry_and_expires_with_its_source() {
    let player = Player::P0;
    let mut base = scenario(player);
    let cage = put(
        &mut base,
        player.other(),
        "Grafdigger's Cage",
        Zone::Battlefield,
    );
    let returned = put(&mut base, player, "Bear Cub", Zone::Graveyard);
    let reanimate = put(&mut base, player, "Zombify", Zone::Hand);
    for barred in [true, false] {
        let mut game = base.clone();
        if !barred {
            game.move_object(cage, Zone::Exile);
        }
        cast(&mut game, reanimate, Some(Target::Card(returned)));
        settle(&mut game);
        assert_eq!(
            game.object_view(returned).zone,
            if barred {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn sorcerer_of_the_fang_targets_an_opponent_or_planeswalker_and_taps_as_a_cost() {
    let player = Player::P1;
    let mut game = scenario(player);
    let sorcerer = put(&mut game, player, "Sorcerer of the Fang", Zone::Battlefield);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: sorcerer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for illegal in [Target::Player(player), Target::Card(bear)] {
        reject(&mut game, Action::ChooseTarget { target: illegal });
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    pay(&mut game);
    assert!(game.object_view(sorcerer).tapped);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn mystic_forge_privately_exposes_and_casts_only_eligible_library_tops() {
    let player = Player::P0;
    for (name, may_cast) in [
        ("Witching Well", true),           // A colored artifact still qualifies.
        ("Ugin, the Spirit Dragon", true), // A colorless nonartifact also qualifies.
        ("Opt", false),
        ("Forest", false),
    ] {
        let mut game = scenario(player);
        let forge = put(&mut game, player, "Mystic Forge", Zone::Battlefield);
        let below = put(&mut game, player, "Island", Zone::Library);
        let top = put(&mut game, player, name, Zone::Library);
        let object = game.object_ref(top);
        assert_eq!(
            game.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            object,
        );
        assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
        assert_eq!(
            game.legal_actions().iter().any(|action| matches!(
                action, Action::AnnounceCast { card } if *card == top
            )),
            may_cast,
            "{name}"
        );
        if may_cast {
            let mut casting = game.clone();
            cast(&mut casting, top, None);
            pass_pair(&mut casting);
            assert_eq!(casting.object_view(top).zone, Zone::Battlefield);
        }
        activate(&mut game, forge, 0, None);
        assert!(game.object_view(forge).tapped);
        assert_eq!(game.state.players[player.index()].life, 19);
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Exile);
        assert_eq!(
            game.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            game.object_ref(below),
        );
    }
}

#[test]
fn golos_grants_only_the_three_exiled_incarnations_and_obeys_land_quota() {
    let player = Player::P0;
    let mut game = scenario(player);
    let golos = put(
        &mut game,
        player,
        "Golos, Tireless Pilgrim",
        Zone::Battlefield,
    );
    let below = put(&mut game, player, "Bear Cub", Zone::Library);
    let land = put(&mut game, player, "Island", Zone::Library);
    let artifact = put(&mut game, player, "Gingerbrute", Zone::Library);
    let spell = put(&mut game, player, "Shock", Zone::Library);
    let spent_land = put(&mut game, player, "Forest", Zone::Hand);
    activate(&mut game, golos, 0, None);
    settle(&mut game);
    assert_eq!(game.object_view(below).zone, Zone::Library);
    for id in [land, artifact, spell] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let land_play = Action::PlayLand { card: land };
    let mut spent = game.clone();
    act(&mut spent, Action::PlayLand { card: spent_land });
    reject(&mut spent, land_play.clone());
    act(&mut game, land_play);
    assert!(!game.object_view(land).tapped);

    let free = Action::AnnounceExileFree {
        card: artifact,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let mut expired = game.clone();
    expired.state.step = Step::End;
    pass_pair(&mut expired);
    assert!(!expired.legal_actions().contains(&free));
    assert_eq!(expired.object_view(artifact).zone, Zone::Exile);

    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, free);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Free
    );
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
}

#[test]
fn pattern_matcher_can_find_a_second_creatures_name_but_not_its_own() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let match_in_library = put(&mut game, player, "Bear Cub", Zone::Library);
    let source_name = put(&mut game, player, "Pattern Matcher", Zone::Library);
    let source = put(&mut game, player, "Pattern Matcher", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let library_before = game.state.players[player.index()].library.clone();
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(
        declined.state.players[player.index()].library,
        library_before
    );
    let decision = Action::ChooseSearch {
        card: match_in_library,
    };
    if !game.legal_actions().contains(&decision) {
        act(&mut game, Action::ChooseOptional { accept: true });
    }
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: source_name });
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    act(&mut game, decision);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(match_in_library).zone, Zone::Hand);
}

#[test]
fn planeswalker_deck_tutors_can_search_each_zone_and_reveal_only_the_named_card() {
    let player = Player::P0;
    for (creature, planeswalker) in [
        ("Sorin's Guide", "Sorin, Vampire Lord"),
        ("Yanling's Harbinger", "Mu Yanling, Celestial Wind"),
    ] {
        let mut root = scenario(player);
        let tutor = put(&mut root, player, creature, Zone::Hand);
        let discard = put(&mut root, player, planeswalker, Zone::Graveyard);
        let top = put(&mut root, player, planeswalker, Zone::Library);
        let other = put(&mut root, player, "Jace, the Perfected Mind", Zone::Library);
        cast(&mut root, tutor, None);
        pass_pair(&mut root);
        pass_pair(&mut root);
        let library_before = root.state.players[player.index()].library.clone();
        for (library, graveyard, selected) in [
            (false, false, None),
            (false, true, Some(discard)),
            (true, false, Some(top)),
            (true, true, Some(discard)),
        ] {
            let mut game = root.clone();
            act(&mut game, Action::ChooseSearchZones { library, graveyard });
            if let Some(card) = selected {
                reject(&mut game, Action::ChooseSearch { card: other });
                act(&mut game, Action::ChooseSearch { card });
                let public_choice = game.observe(player.other()).zone_search.unwrap();
                assert!(public_choice.cards.is_none() && public_choice.selected.is_none());
                if game.legal_actions().contains(&Action::FinishSearch) {
                    act(&mut game, Action::FinishSearch);
                }
                settle(&mut game);
                assert_eq!(game.object_view(card).zone, Zone::Hand);
                assert!(
                    game.observe(player.other())
                        .known_hand
                        .contains(&game.object_ref(card))
                );
            } else {
                act(&mut game, Action::FinishSearch);
                settle(&mut game);
                assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
                assert_eq!(game.object_view(top).zone, Zone::Library);
            }
            if !library {
                assert_eq!(game.state.players[player.index()].library, library_before);
            }
        }
    }
}

#[test]
fn vilis_draws_for_each_paid_life_event_while_warchief_grows_only_on_the_first() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vilis = put(
        &mut game,
        player,
        "Vilis, Broker of Blood",
        Zone::Battlefield,
    );
    let warchief = put(&mut game, player, "Vengeful Warchief", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    for activation in [1, 2] {
        activate(&mut game, vilis, 0, Some(Target::Card(victim)));
        assert_eq!(game.state.players[player.index()].life, 20 - 2 * activation);
        for _ in 0..2 {
            if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut game, |action| {
                    matches!(action, Action::PutTrigger { .. })
                });
            }
        }
        settle(&mut game);
        assert_eq!(game.hand_count(player), 2 * activation as usize);
        assert_eq!(game.counter_count(warchief, CounterKind::PlusOne), 1);
        assert_eq!(game.object_view(victim).power, 3 - activation);
        assert_eq!(game.object_view(victim).toughness, 3 - activation);
    }
}

#[test]
fn hammer_and_axe_move_their_bonuses_with_the_equipment() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Snapping Drake", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let hammer = put(&mut game, player, "Colossus Hammer", Zone::Battlefield);
    let axe = put(&mut game, player, "Marauder's Axe", Zone::Battlefield);
    activate(&mut game, hammer, 0, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (13, 12));
    assert!(!game.keywords(first).contains(Keywords::FLYING));
    activate(&mut game, hammer, 0, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(stats(&game, second), (12, 12));
    assert!(game.keywords(first).contains(Keywords::FLYING));
    activate(&mut game, axe, 0, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (5, 2));
}

#[test]
fn heart_piercer_bow_targets_a_creature_controlled_by_the_defender() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bow = put(&mut game, player, "Heart-Piercer Bow", Zone::Battlefield);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let defender = put(&mut game, player.other(), "Soulmender", Zone::Battlefield);
    activate(&mut game, bow, 0, Some(Target::Card(attacker)));
    settle(&mut game);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(defender),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(defender).zone, Zone::Graveyard);
}

#[test]
fn diamond_knight_grows_only_from_its_controllers_chosen_color_spells() {
    let player = Player::P0;
    let mut game = scenario(player);
    let knight = put(&mut game, player, "Diamond Knight", Zone::Hand);
    cast(&mut game, knight, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(ChoiceColor::Blue),
        },
    );
    assert!(game.keywords(knight).contains(Keywords::VIGILANCE));
    let red = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, red, Some(Target::Player(player.other())));
    settle(&mut game);
    assert_eq!(game.counter_count(knight, CounterKind::PlusOne), 0);
    let blue = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, blue, None);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(knight, CounterKind::PlusOne), 1);
}

#[test]
fn lotus_field_sacrifices_two_distinct_lands_and_makes_three_of_one_color() {
    let player = Player::P0;
    let mut game = scenario(player);
    let lotus = put(&mut game, player, "Lotus Field", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    act(&mut game, Action::PlayLand { card: lotus });
    assert!(game.object_view(lotus).tapped);
    assert!(game.keywords(lotus).contains(Keywords::HEXPROOF));
    pass_pair(&mut game);
    for chosen in [forest, island] {
        let object = game.object_ref(chosen);
        act(&mut game, Action::Sacrifice { object });
    }
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    settle(&mut game);
    for id in [forest, island] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    game.state.objects[lotus as usize].tapped = false;
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::ActivateMana {
            card: lotus,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 3, 0, 0],
        },
    );
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 3, 0, 0]);
}

#[test]
fn manifold_key_untaps_another_artifact_or_makes_a_creature_unblockable() {
    let player = Player::P0;
    let mut game = scenario(player);
    let key = put(&mut game, player, "Manifold Key", Zone::Battlefield);
    let artifact = put(
        &mut game,
        player.other(),
        "Steel Overseer",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[artifact as usize].tapped = true;
    let announce = Action::AnnounceActivate {
        card: key,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, announce);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(key),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(!game.object_view(artifact).tapped);
    game.state.objects[key as usize].tapped = false;
    assert!(game.can_block_pair(artifact, bear));
    activate(&mut game, key, 1, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.keywords(bear).contains(Keywords::CANT_BE_BLOCKED));
    assert!(!game.can_block_pair(artifact, bear));
    for _ in 0..2 {
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
    }
    assert!(game.can_block_pair(artifact, bear));
}

#[test]
fn salvager_and_vial_sacrifice_themselves_as_costs_for_distinct_effects() {
    let player = Player::P0;
    let mut game = scenario(player);
    let salvager = put(&mut game, player, "Salvager of Ruin", Zone::Battlefield);
    let vial = put(&mut game, player, "Vial of Dragonfire", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let milled = put(&mut game, player, "Candy Trail", Zone::Graveyard);
    activate(&mut game, vial, 0, Some(Target::Card(target)));
    assert_eq!(game.object_view(vial).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: salvager,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(milled),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(vial),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(salvager).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(vial).zone, Zone::Hand);
}

#[test]
fn rule_of_law_counts_each_players_casts_from_before_it_entered() {
    let player = Player::P0;
    let mut game = scenario(player);
    let law = put(&mut game, player, "Rule of Law", Zone::Hand);
    let second = put(&mut game, player, "Shock", Zone::Hand);
    let other_first = put(&mut game, player.other(), "Shock", Zone::Hand);
    let other_second = put(&mut game, player.other(), "Opt", Zone::Hand);
    cast(&mut game, law, None);
    settle(&mut game);
    reject(&mut game, Action::AnnounceCast { card: second });
    act(&mut game, Action::Pass);
    cast(&mut game, other_first, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[player.index()].life, 18);
    game.state.priority = player.other();
    reject(&mut game, Action::AnnounceCast { card: other_second });
}

#[test]
fn sage_and_soulmender_gain_life_and_row_denizen_mills_only_for_another_blue_entrant() {
    let player = Player::P0;
    let mut game = scenario(player);
    let denizen = put(&mut game, player, "Sage's Row Denizen", Zone::Hand);
    let sage = put(&mut game, player, "Savannah Sage", Zone::Hand);
    let mender = put(&mut game, player, "Soulmender", Zone::Battlefield);
    let drake = put(&mut game, player, "Snapping Drake", Zone::Hand);
    cast(&mut game, denizen, None);
    settle(&mut game);
    cast(&mut game, sage, None);
    settle(&mut game);
    activate(&mut game, mender, 0, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert!(game.object_view(mender).tapped);
    assert_eq!(game.state.players[player.other().index()].library.len(), 8);
    cast(&mut game, drake, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].library.len(), 6);
}

#[test]
fn guardian_and_captain_have_vigilance_and_sentry_leaves_a_counter() {
    let player = Player::P0;
    let mut game = scenario(player);
    let guardian = put(&mut game, player, "Serra's Guardian", Zone::Battlefield);
    let captain = put(&mut game, player, "Squad Captain", Zone::Hand);
    let sentry = put(&mut game, player, "Steadfast Sentry", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert!(
        game.keywords(guardian)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert!(game.keywords(bear).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(enemy).contains(Keywords::VIGILANCE));
    cast(&mut game, captain, None);
    settle(&mut game);
    assert_eq!(game.counter_count(captain, CounterKind::PlusOne), 3);
    game.move_object(guardian, Zone::Graveyard);
    assert!(!game.keywords(bear).contains(Keywords::VIGILANCE));
    assert!(game.keywords(captain).contains(Keywords::VIGILANCE));
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(sentry)));
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 1);
}

#[test]
fn sleep_paralysis_taps_its_recipient_and_vengeance_requires_it_to_stay_tapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Sleep Paralysis", Zone::Hand);
    let vengeance = put(&mut game, player, "Take Vengeance", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: vengeance });
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.object_view(bear).tapped);
    let mut untap_step = game.clone();
    untap_step.state.active = player.other();
    untap_step.untap_active_player();
    assert!(untap_step.object_view(bear).tapped);
    cast(&mut game, vengeance, Some(Target::Card(bear)));
    let mut untapped = game.clone();
    untapped.state.objects[bear as usize].tapped = false;
    settle(&mut untapped);
    assert_eq!(untapped.object_view(bear).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn sorins_thirst_and_opportunist_gain_life_from_their_own_distinct_effects() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vampire = put(&mut game, player, "Vampire Opportunist", Zone::Battlefield);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let thirst = put(&mut game, player, "Sorin's Thirst", Zone::Hand);
    cast(&mut game, thirst, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 22);
    activate(&mut game, vampire, 0, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn winged_words_costs_less_with_flying_granted_by_zephyr_charge() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let charge = put(&mut game, player, "Zephyr Charge", Zone::Battlefield);
    let words = put(&mut game, player, "Winged Words", Zone::Hand);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: words });
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 2];
    activate(&mut game, charge, 0, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.keywords(bear).contains(Keywords::FLYING));
    cast(&mut game, words, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 2);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn tales_end_counters_a_legendary_spell_and_rejects_an_ordinary_creature_spell() {
    let player = Player::P0;
    for (spell, valid) in [("Golos, Tireless Pilgrim", true), ("Bear Cub", false)] {
        let mut game = scenario(player);
        let source = put(&mut game, player, spell, Zone::Hand);
        let end = put(&mut game, player.other(), "Tale's End", Zone::Hand);
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        let announcement = Action::AnnounceCast { card: end };
        if valid {
            let target = Target::Spell(source);
            cast(&mut game, end, Some(target));
            settle(&mut game);
            assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        } else {
            reject(&mut game, announcement);
        }
    }

    for triggered in [false, true] {
        let mut game = scenario(player);
        let end = put(&mut game, player.other(), "Tale's End", Zone::Hand);
        if triggered {
            let sage = put(&mut game, player, "Savannah Sage", Zone::Hand);
            cast(&mut game, sage, None);
            pass_pair(&mut game);
        } else {
            let mender = put(&mut game, player, "Soulmender", Zone::Battlefield);
            activate(&mut game, mender, 0, None);
        }
        let packet = game.state.stack.last().unwrap();
        assert_eq!(
            matches!(packet.kind, StackKind::TriggeredAbility { .. }),
            triggered
        );
        let ability = Target::Stack(packet.id);
        act(&mut game, Action::Pass);
        cast(&mut game, end, Some(ability));
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn tectonic_rift_destroys_a_land_and_stops_ground_creatures_from_blocking() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let ground = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let flyer = put(
        &mut game,
        player.other(),
        "Snapping Drake",
        Zone::Battlefield,
    );
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let rift = put(&mut game, player, "Tectonic Rift", Zone::Hand);
    cast(&mut game, rift, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: ground,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker,
            blocker: flyer,
        },
    );
}

#[test]
fn icon_of_ancestry_boosts_and_privately_selects_the_chosen_creature_type() {
    let player = Player::P0;
    let mut game = scenario(player);
    let icon = put(&mut game, player, "Icon of Ancestry", Zone::Hand);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy_bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let wrong = put(&mut game, player, "Gingerbrute", Zone::Library);
    let found = put(&mut game, player, "Bear Cub", Zone::Library);
    cast(&mut game, icon, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    assert_eq!(stats(&game, bear), (3, 3));
    assert_eq!(stats(&game, enemy_bear), (2, 2));
    activate(&mut game, icon, 0, None);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: wrong });
    act(&mut game, Action::SelectLibrary { card: found });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(found))
    );
    assert_eq!(game.object_view(wrong).zone, Zone::Library);
}

#[test]
fn weaponsmith_reserves_its_mana_for_artifacts_and_finds_either_named_card() {
    let player = Player::P0;
    for name in ["Heart-Piercer Bow", "Vial of Dragonfire"] {
        let mut game = scenario(player);
        let smith = put(&mut game, player, "Renowned Weaponsmith", Zone::Battlefield);
        let named = put(&mut game, player, name, Zone::Library);
        let wrong = put(&mut game, player, "Gingerbrute", Zone::Library);
        let bear = put(&mut game, player, "Bear Cub", Zone::Hand);
        let artifact = put(&mut game, player, "Heart-Piercer Bow", Zone::Hand);
        let mut mana = game.clone();
        mana.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
        act(
            &mut mana,
            Action::ActivateMana {
                card: smith,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: [0, 0, 0, 0, 0, 2],
            },
        );
        reject(&mut mana, Action::AnnounceCast { card: bear });
        cast(&mut mana, artifact, None);
        settle(&mut mana);
        assert_eq!(mana.object_view(artifact).zone, Zone::Battlefield);
        activate(&mut game, smith, 1, None);
        pass_pair(&mut game);
        reject(&mut game, Action::ChooseSearch { card: wrong });
        act(&mut game, Action::ChooseSearch { card: named });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(named).zone, Zone::Hand);
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(named))
        );
    }
}

#[test]
fn sphinx_targets_an_enemy_and_wavecrasher_returns_another_own_creature_without_targeting() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sphinx = put(&mut game, player, "Riddlemaster Sphinx", Zone::Hand);
    let wave = put(&mut game, player, "Yarok's Wavecrasher", Zone::Hand);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, sphinx, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(enemy).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Hand);
    cast(&mut game, wave, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let choice = game.object_ref(ally);
    let cannot_choose_source = game.object_ref(wave);
    reject(
        &mut game,
        Action::ChooseEffectObject {
            object: cannot_choose_source,
        },
    );
    act(&mut game, Action::ChooseEffectObject { object: choice });
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Hand);
}

#[test]
fn scholar_of_the_ages_recovers_two_distinct_own_instants_or_sorceries() {
    let player = Player::P0;
    let mut game = scenario(player);
    let scholar = put(&mut game, player, "Scholar of the Ages", Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Winged Words", Zone::Graveyard);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    cast(&mut game, scholar, None);
    pass_pair(&mut game);
    for card in [creature, enemy] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    for card in [instant, sorcery] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.hand_count(player), 2);
    for card in [instant, sorcery] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn sorin_vampire_lord_offers_optional_growth_damage_and_permanent_vampire_theft() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sorin = put(&mut game, player, "Sorin, Vampire Lord", Zone::Hand);
    let vampire = put(
        &mut game,
        player,
        "Vampire of the Dire Moon",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let prize = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, sorin, None);
    settle(&mut game);
    assert_eq!(game.counter_count(sorin, CounterKind::Loyalty), 4);
    game.add_counter(sorin, CounterKind::Loyalty, 4);
    for (ability, target, loyalty) in [
        (0, Some(Target::Card(vampire)), 9),
        (1, Some(Target::Player(player.other())), 6),
        (2, None, 0),
    ] {
        let mut branch = game.clone();
        activate(&mut branch, sorin, ability, target);
        settle(&mut branch);
        assert_eq!(branch.counter_count(sorin, CounterKind::Loyalty), loyalty);
        match ability {
            0 => assert_eq!(stats(&branch, vampire), (3, 1)),
            1 => {
                assert_eq!(branch.state.players[player.index()].life, 24);
                assert_eq!(branch.state.players[player.other().index()].life, 16);
            }
            2 => {
                assert_eq!(branch.object_view(sorin).zone, Zone::Graveyard);
                assert!(!branch.legal_actions().iter().any(|a| matches!(
                    a, Action::AnnounceSelfGrantedAbility { source, .. } if source.card == bear
                )));
                choose(&mut branch, |a| {
                    matches!(
                        a, Action::AnnounceSelfGrantedAbility { source, .. } if source.card == vampire
                    )
                });
                act(
                    &mut branch,
                    Action::ChooseTarget {
                        target: Target::Card(prize),
                    },
                );
                if matches!(branch.state.pending, Pending::PayCosts { .. }) {
                    pay(&mut branch);
                }
                settle(&mut branch);
                assert!(branch.object_view(vampire).tapped);
                branch.state.step = Step::End;
                pass_pair(&mut branch);
                assert_eq!(branch.object_view(prize).controller, player);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn mystic_and_warden_discount_only_their_own_matching_spells_and_shaman_grows_for_fliers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mystic = put(&mut game, player, "Starfield Mystic", Zone::Battlefield);
    let warden = put(&mut game, player, "Warden of Evos Isle", Zone::Battlefield);
    let shaman = put(&mut game, player, "Waterkin Shaman", Zone::Battlefield);
    let aura = put(&mut game, player, "Sleep Paralysis", Zone::Hand);
    let drake = put(&mut game, player, "Snapping Drake", Zone::Hand);
    let wrong = put(&mut game, player, "Pattern Matcher", Zone::Hand);
    let opponent_body = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let enemy_aura = put(&mut game, player.other(), "Rule of Law", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 4];
    let mut isolated = game.clone();
    isolated.state.players[player.index()].mana = [0, 1, 0, 0, 0, 2];
    reject(&mut isolated, Action::AnnounceCast { card: wrong });
    game.move_object(enemy_aura, Zone::Graveyard);
    cast(&mut game, aura, Some(Target::Card(opponent_body)));
    settle(&mut game);
    assert_eq!(stats(&game, shaman), (2, 1));
    cast(&mut game, drake, None);
    settle(&mut game);
    assert_eq!(stats(&game, shaman), (3, 2));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    game.move_object(warden, Zone::Graveyard);
    let disenchant = put(&mut game, player, "Disenchant", Zone::Hand);
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    cast(&mut game, disenchant, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.counter_count(mystic, CounterKind::PlusOne), 1);
}

#[test]
fn trusted_pegasus_targets_only_a_ground_creature_that_also_attacked() {
    let player = Player::P0;
    let mut game = scenario(player);
    let pegasus = put(&mut game, player, "Trusted Pegasus", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let sidelined = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [pegasus, bear] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    for card in [pegasus, sidelined] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    settle(&mut game);
    assert!(game.keywords(bear).contains(Keywords::FLYING));
}

#[test]
fn golos_may_decline_its_entry_search_or_put_a_nonbasic_land_onto_the_battlefield_tapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let golos = put(&mut game, player, "Golos, Tireless Pilgrim", Zone::Hand);
    let cave = put(&mut game, player, "Cryptic Caves", Zone::Library);
    let wrong = put(&mut game, player, "Bear Cub", Zone::Library);
    cast(&mut game, golos, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(cave).zone, Zone::Library);
    assert_eq!(
        decline.state.players[player.index()].library,
        game.state.players[player.index()].library
    );
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: cave });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(cave).zone, Zone::Battlefield);
    assert!(game.object_view(cave).tapped);
    assert_eq!(game.object_view(wrong).zone, Zone::Library);
}
