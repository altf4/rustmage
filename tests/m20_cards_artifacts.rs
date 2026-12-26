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
        ("Witching Well", true), // A colored artifact still qualifies.
        ("Farfinder", true),     // A colorless nonartifact also qualifies.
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
                action, Action::AnnounceLibraryTop { object: selected, .. } if *selected == object
            )),
            may_cast,
            "{name}"
        );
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
                assert!(game.observe(player.other()).search_choice.is_none());
                act(&mut game, Action::ChooseSearch { card });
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
