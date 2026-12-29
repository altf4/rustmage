//! Acceptance scenarios for the SNC gold, artifact, and land identities.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
}

fn mana_outputs(game: &Game, card: CardId) -> Vec<(usize, Action)> {
    let player = game.actor().unwrap();
    let mut outputs: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| {
            let production = match action {
                Action::ActivateMana {
                    card: source,
                    production,
                    ..
                }
                | Action::TapGrantedMana {
                    card: source,
                    production,
                    ..
                } if source == card => production,
                Action::TapMana { card: source } if source == card => {
                    let mut branch = game.clone();
                    act(&mut branch, action.clone());
                    let before = game.state.players[player.index()].mana;
                    let after = branch.state.players[player.index()].mana;
                    std::array::from_fn(|index| after[index] - before[index])
                }
                _ => return None,
            };
            assert_eq!(production.iter().sum::<u32>(), 1);
            let color = production.iter().position(|amount| *amount == 1).unwrap();
            Some((color, action))
        })
        .collect();
    outputs.sort_by_key(|(color, _)| *color);
    outputs
}

#[test]
fn snc_basics_are_untapped_and_produce_one_exact_basic_mana() {
    let p = Player::P0;
    for (name, color) in [
        ("Plains", 0),
        ("Island", 1),
        ("Swamp", 2),
        ("Mountain", 3),
        ("Forest", 4),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(!game.object_view(land).tapped, "{name}");
        let [(output, action)] = mana_outputs(&game, land).try_into().unwrap();
        assert_eq!(output, color, "{name}");
        let mut expected = [8; 6];
        expected[color] += 1;
        act(&mut game, action);
        assert_eq!(game.state.players[p.index()].mana, expected, "{name}");
        assert!(game.object_view(land).tapped, "{name}");
    }
}

#[test]
fn snc_draw_lands_enter_tapped_then_offer_both_colors_or_the_paid_draw() {
    for p in [Player::P0, Player::P1] {
        for (name, colors) in [
            ("Botanical Plaza", [0, 4]),
            ("Racers' Ring", [3, 4]),
            ("Skybridge Towers", [0, 1]),
            ("Tramway Station", [2, 3]),
            ("Waterfront District", [1, 2]),
        ] {
            let mut game = scenario(p);
            let land = put(&mut game, p, name, Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
            assert!(game.object_view(land).tapped, "{name}");
            assert!(mana_outputs(&game, land).is_empty(), "{name}");
            game.state.objects[land as usize].tapped = false;
            let outputs = mana_outputs(&game, land);
            assert_eq!(
                outputs.iter().map(|(color, _)| *color).collect::<Vec<_>>(),
                colors,
                "{name}"
            );
            for (color, action) in outputs {
                let mut branch = game.clone();
                act(&mut branch, action);
                assert_eq!(branch.state.players[p.index()].mana[color], 9);
                assert!(branch.object_view(land).tapped);
            }
            game.state.players[p.index()].mana = [8; 6];
            game.state.players[p.index()].mana[colors[0]] = 0;
            reject(
                &mut game,
                Action::AnnounceActivate {
                    card: land,
                    ability: 1,
                    counter_payment: Counters::default(),
                },
            );
            game.state.players[p.index()].mana = [8; 6];
            activate(&mut game, land, 1);
            assert_eq!(game.object_view(land).zone, Zone::Graveyard, "{name}");
            settle(&mut game);
            assert_eq!(
                game.state.players[p.index()].cards_drawn_this_turn,
                1,
                "{name}"
            );
        }
    }
}

#[test]
fn snc_typed_trilands_offer_the_three_inherent_colors_and_cycle_for_three() {
    let p = Player::P0;
    for (name, colors) in [
        ("Jetmir's Garden", [0, 3, 4]),
        ("Raffine's Tower", [0, 1, 2]),
        ("Spara's Headquarters", [0, 1, 4]),
        ("Xander's Lounge", [1, 2, 3]),
        ("Ziatora's Proving Ground", [2, 3, 4]),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Hand);
        let mut cycle = game.clone();
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped, "{name}");
        assert!(mana_outputs(&game, land).is_empty(), "{name}");
        game.state.objects[land as usize].tapped = false;
        assert_eq!(
            mana_outputs(&game, land)
                .iter()
                .map(|(color, _)| *color)
                .collect::<Vec<_>>(),
            colors,
            "{name}"
        );
        cycle.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
        activate(&mut cycle, land, 0);
        assert_eq!(cycle.state.players[p.index()].mana, [0; 6]);
        assert_eq!(cycle.object_view(land).zone, Zone::Graveyard);
        settle(&mut cycle);
        assert_eq!(
            cycle.state.players[p.index()].cards_drawn_this_turn,
            1,
            "{name}"
        );
    }
}

#[test]
fn snc_search_lands_sacrifice_then_search_only_their_three_basic_types() {
    for p in [Player::P0, Player::P1] {
        for (name, types) in [
            ("Brokers Hideout", ["Forest", "Plains", "Island"]),
            ("Cabaretti Courtyard", ["Mountain", "Forest", "Plains"]),
            ("Maestros Theater", ["Island", "Swamp", "Mountain"]),
            ("Obscura Storefront", ["Plains", "Island", "Swamp"]),
            ("Riveteers Overlook", ["Swamp", "Mountain", "Forest"]),
        ] {
            let mut game = scenario(p);
            let fetch = put(&mut game, p, name, Zone::Hand);
            let basics = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .map(|name| (name, put(&mut game, p, name, Zone::Library)));
            let tri = put(&mut game, p, "Jetmir's Garden", Zone::Library);
            let enemy = put(&mut game, p.other(), types[0], Zone::Library);
            act(&mut game, Action::PlayLand { card: fetch });
            assert!(!game.object_view(fetch).tapped, "{name}");
            let mut prevented = game.clone();
            with_prevented_zone_move(game.object_ref(fetch), || pass_pair(&mut prevented));
            assert_eq!(prevented.object_view(fetch).zone, Zone::Battlefield);
            assert!(prevented.state.stack.is_empty());
            assert!(prevented.observe(p).search_choice.is_none());
            pass_pair(&mut game);
            assert_eq!(game.object_view(fetch).zone, Zone::Graveyard, "{name}");
            assert_eq!(game.state.players[p.index()].life, 20);
            pass_pair(&mut game);
            assert!(game.observe(p).search_choice.is_some(), "{name}");
            assert!(game.observe(p.other()).search_choice.is_none());
            reject(&mut game, Action::ChooseSearch { card: tri });
            reject(&mut game, Action::ChooseSearch { card: enemy });
            for (basic, card) in basics {
                if types.contains(&basic) {
                    let mut branch = game.clone();
                    act(&mut branch, Action::ChooseSearch { card });
                    if branch.legal_actions().contains(&Action::FinishSearch) {
                        act(&mut branch, Action::FinishSearch);
                    }
                    assert!(branch.on_battlefield(card), "{name}: {basic}");
                    assert!(branch.object_view(card).tapped);
                    assert_eq!(branch.state.players[p.index()].life, 21);
                } else {
                    reject(&mut game, Action::ChooseSearch { card });
                }
            }
            act(&mut game, Action::FinishSearch);
            assert_eq!(game.state.players[p.index()].life, 21);
        }
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn announce_ability(game: &mut Game, source: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn equip(game: &mut Game, source: CardId, ability: u16, recipient: CardId) {
    announce_ability(game, source, ability);
    act(game, target(recipient));
    pay(game);
    settle(game);
}

fn crew(game: &mut Game, source: CardId, ability: u16, member: CardId) {
    announce_ability(game, source, ability);
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(game);
    }
    let object = game.object_ref(member);
    act(game, Action::ChooseCrewer { object });
    if game.legal_actions().contains(&Action::FinishCrew) {
        act(game, Action::FinishCrew);
    }
    settle(game);
}

#[test]
fn arc_spitter_uses_the_equipped_creatures_actual_blocker() {
    let p = Player::P0;
    let mut game = scenario(p);
    let arc = put(&mut game, p, "Arc Spitter", Zone::Battlefield);
    let bearer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mountain = put(&mut game, p, "Mountain", Zone::Battlefield);
    equip(&mut game, arc, 1, bearer);
    assert_eq!(
        game.object_view(arc).attached_to,
        Some(game.object_ref(bearer))
    );
    let grantor = game.object_ref(arc);
    let damage = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    reject(&mut game, damage.clone());
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: bearer });
    act(&mut game, Action::Attack { card: second });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            attacker: bearer,
            blocker,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker: second,
            blocker: unrelated,
        },
    );
    act(&mut game, Action::FinishBlockers);
    act(&mut game, Action::TapMana { card: mountain });
    act(&mut game, damage);
    reject(&mut game, target(unrelated));
    act(&mut game, target(blocker));
    pay(&mut game);
    game.move_object(arc, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(blocker).damage, 1);
    assert_eq!(game.object_view(unrelated).damage, 0);
}

#[test]
fn brass_knuckles_copies_on_cast_and_needs_two_equipment_on_one_bearer() {
    let p = Player::P0;
    let mut game = scenario(p);
    let original = put(&mut game, p, "Brass Knuckles", Zone::Hand);
    let bearer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, original, None);
    settle(&mut game);
    let [copy] = game
        .controlled_token_ids(p)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(game.object_view(copy).name(), "Brass Knuckles");
    equip(&mut game, original, 0, bearer);
    equip(&mut game, copy, 0, other);
    assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
    equip(&mut game, copy, 0, bearer);
    assert!(game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
    assert!(!game.keywords(other).contains(Keywords::DOUBLE_STRIKE));
    game.move_object(original, Zone::Graveyard);
    assert!(!game.keywords(bearer).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn cement_shoes_taps_during_the_bearers_end_step_and_skips_its_untap_step() {
    let p = Player::P0;
    let mut game = scenario(p);
    let equipment = put(&mut game, p, "Cement Shoes", Zone::Battlefield);
    let bearer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    equip(&mut game, equipment, 0, bearer);
    assert_eq!(stats(&game, bearer), (5, 5));
    game.begin_step(Step::End);
    game.prepare_triggers();
    let mut detached = game.clone();
    detached.move_object(equipment, Zone::Graveyard);
    settle(&mut detached);
    assert!(detached.object_view(bearer).tapped);
    assert_eq!(stats(&detached, bearer), (2, 2));
    settle(&mut game);
    assert!(game.object_view(bearer).tapped);
    game.untap_active_player();
    assert!(game.object_view(bearer).tapped);
    game.untap_objects(&[bearer], untap_rules::UntapCause::Effect);
    assert!(!game.object_view(bearer).tapped);
}

#[test]
fn chrome_cat_scries_privately_and_halo_scarab_pays_exact_graveyard_exile() {
    let p = Player::P0;
    let mut game = scenario(p);
    let cat = put(&mut game, p, "Chrome Cat", Zone::Hand);
    let top = put(&mut game, p, "Opt", Zone::Library);
    let scarab = put(&mut game, p, "Halo Scarab", Zone::Graveyard);
    cast(&mut game, cat, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, cat), (3, 2));
    pass_pair(&mut game);
    assert!(game.observe(p).library_choice.is_some());
    assert!(game.observe(p.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[p.index()].library.first(), Some(&top));
    activate(&mut game, scarab, 0);
    assert_eq!(game.object_view(scarab).zone, Zone::Exile);
    assert_eq!(game.controlled_token_ids(p).count(), 0);
    settle(&mut game);
    let [token] = game
        .controlled_token_ids(p)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert!(game.object_view(token).has_subtype("Treasure"));
}

#[test]
fn getaway_car_returns_the_creature_that_crewed_it() {
    let p = Player::P0;
    let mut game = scenario(p);
    let car = put(&mut game, p, "Getaway Car", Zone::Battlefield);
    let worker = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let unrelated = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    crew(&mut game, car, 0, worker);
    assert_eq!(stats(&game, car), (4, 3));
    assert!(game.keywords(car).contains(Keywords::HASTE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: car });
    act(&mut game, Action::FinishAttackers);
    reject(&mut game, target(unrelated));
    act(&mut game, target(worker));
    settle(&mut game);
    assert_eq!(game.object_view(worker).zone, Zone::Hand);
}

#[test]
fn gilded_pinions_makes_treasure_and_quick_draw_grants_first_strike_only_on_entry() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pinions = put(&mut game, p, "Gilded Pinions", Zone::Hand);
    let dagger = put(&mut game, p, "Quick-Draw Dagger", Zone::Hand);
    let bearer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, pinions, None);
    settle(&mut game);
    assert_eq!(
        game.controlled_token_ids(p)
            .filter(|&id| game.object_view(id).has_subtype("Treasure"))
            .count(),
        1
    );
    equip(&mut game, pinions, 0, bearer);
    assert!(game.keywords(bearer).contains(Keywords::FLYING));
    assert!(game.keywords(dagger).contains(Keywords::FLASH));
    cast(&mut game, dagger, None);
    pass_pair(&mut game);
    act(&mut game, target(bearer));
    let mut removed = game.clone();
    removed.move_object(dagger, Zone::Graveyard);
    settle(&mut removed);
    assert!(removed.keywords(bearer).contains(Keywords::FIRST_STRIKE));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (3, 3));
    assert!(game.keywords(bearer).contains(Keywords::FIRST_STRIKE));
    equip(&mut game, dagger, 0, other);
    assert_eq!(stats(&game, other), (3, 3));
    assert!(!game.keywords(other).contains(Keywords::FIRST_STRIKE));
    game.move_object(pinions, Zone::Graveyard);
    assert!(!game.keywords(bearer).contains(Keywords::FLYING));
}

#[test]
fn luxior_counts_all_counters_and_uses_its_two_target_restrictions() {
    let p = Player::P0;
    let mut game = scenario(p);
    let luxior = put(&mut game, p, "Luxior, Giada's Gift", Zone::Battlefield);
    let walker = put(&mut game, p, "Jace, the Perfected Mind", Zone::Battlefield);
    let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 3);
    game.add_counter(walker, CounterKind::Time, 2);
    game.add_counter(creature, CounterKind::Shield, 1);
    announce_ability(&mut game, luxior, 0);
    reject(&mut game, target(creature));
    act(&mut game, target(walker));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(walker).is_creature());
    assert_eq!(game.object_view(walker).kinds & 64, 0);
    assert_eq!(stats(&game, walker), (5, 5));
    equip(&mut game, luxior, 1, creature);
    assert_eq!(game.object_view(walker).kinds & 64, 64);
    assert_eq!(stats(&game, creature), (3, 3));
}

#[test]
fn ominous_parcel_has_two_distinct_tap_sacrifice_payments() {
    let p = Player::P0;
    let mut game = scenario(p);
    let search = put(&mut game, p, "Ominous Parcel", Zone::Battlefield);
    let damage = put(&mut game, p, "Ominous Parcel", Zone::Battlefield);
    let island = put(&mut game, p, "Island", Zone::Library);
    let nonbasic = put(&mut game, p, "Raffine's Tower", Zone::Library);
    let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    activate(&mut game, search, 0);
    assert_eq!(game.object_view(search).zone, Zone::Graveyard);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    act(&mut game, Action::ChooseSearch { card: island });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(island).zone, Zone::Hand);
    announce_ability(&mut game, damage, 1);
    act(&mut game, target(creature));
    pay(&mut game);
    assert_eq!(game.object_view(damage).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn paragon_uses_exactly_three_colors_for_a_permanent_counter() {
    let p = Player::P0;
    for (mana, counters) in [([1, 1, 1, 0, 0, 0], 1), ([1, 1, 0, 0, 0, 1], 0)] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Paragon of Modernity", Zone::Battlefield);
        game.state.players[p.index()].mana = mana;
        activate(&mut game, source, 0);
        settle(&mut game);
        assert!(game.keywords(source).contains(Keywords::FLYING));
        assert_eq!(stats(&game, source), (3, 3));
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), counters);
    }
}

#[test]
fn scuttling_butler_rechecks_both_permanents_and_bookcase_grants_evasion() {
    let p = Player::P0;
    let mut game = scenario(p);
    let butler = put(&mut game, p, "Scuttling Butler", Zone::Battlefield);
    let bookcase = put(&mut game, p, "Suspicious Bookcase", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(game.can_block_pair(blocker, butler));
    let first = put(&mut game, p, "Queza, Augur of Agonies", Zone::Battlefield);
    put(&mut game, p, "Jetmir's Fixer", Zone::Battlefield);
    assert!(game.keywords(bookcase).contains(Keywords::DEFENDER));
    announce_ability(&mut game, bookcase, 0);
    act(&mut game, target(butler));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(bookcase).tapped);
    assert!(game.keywords(butler).contains(Keywords::CANT_BE_BLOCKED));
    for observer in [p, p.other()] {
        assert!(game.observe(observer).keyword_effects.iter().any(|row| {
            row.recipient == game.object_ref(butler)
                && row.origin
                    == (KeywordEffectOrigin::Resolution {
                        source: game.object_ref(bookcase),
                    })
                && row.keywords == Keywords::NONE
                && row.rules == Keywords::CANT_BE_BLOCKED
        }));
    }
    assert!(!game.can_block_pair(blocker, butler));
    let mut blanked = game.clone();
    let spell = put(&mut blanked, p, "Mercurial Transformation", Zone::Hand);
    cast(&mut blanked, spell, Some(Target::Card(butler)));
    pass_pair(&mut blanked);
    act(&mut blanked, Action::ChooseOptional { accept: true });
    settle(&mut blanked);
    assert_eq!(stats(&blanked, butler), (1, 1));
    assert!(!blanked.can_block_pair(blocker, butler));
    for _ in 0..2 {
        blanked.begin_step(Step::Cleanup);
        blanked.finish_cleanup();
    }
    assert!(blanked.can_block_pair(blocker, butler));
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    let mut lost = game.clone();
    lost.move_object(first, Zone::Graveyard);
    settle(&mut lost);
    assert!(!lost.keywords(butler).contains(Keywords::DOUBLE_STRIKE));
    settle(&mut game);
    assert!(game.keywords(butler).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn unlicensed_hearse_uses_one_graveyard_and_grows_only_from_exact_linked_cards() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hearse = put(&mut game, p, "Unlicensed Hearse", Zone::Battlefield);
    let crewer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, p, "Opt", Zone::Graveyard);
    let second = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut game, p.other(), "Opt", Zone::Graveyard);
    announce_ability(&mut game, hearse, 0);
    act(&mut game, target(first));
    reject(&mut game, target(enemy));
    act(&mut game, target(second));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    crew(&mut game, hearse, 1, crewer);
    assert_eq!(stats(&game, hearse), (2, 2));
    game.move_object(second, Zone::Hand);
    assert_eq!(stats(&game, hearse), (1, 1));
    game.move_object(hearse, Zone::Exile);
    game.move_object(hearse, Zone::Battlefield);
    game.state.objects[crewer as usize].tapped = false;
    crew(&mut game, hearse, 1, crewer);
    assert_eq!(game.object_view(hearse).zone, Zone::Graveyard);
}

fn choose_target(game: &mut Game, choice: Target) {
    act(game, Action::ChooseTarget { target: choice });
}

fn cast_mode(game: &mut Game, source: CardId, mode: u16, choice: Option<Target>) {
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseMode { mode });
    if let Some(choice) = choice {
        choose_target(game, choice);
    }
    pay(game);
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn token(game: &mut Game, owner: Player, recipe: u16) -> CardId {
    spawn(
        game,
        owner,
        Card::from_catalogue_id(recipe),
        Zone::Battlefield,
    )
}

fn count_subtype(game: &Game, owner: Player, subtype: &str) -> usize {
    game.controlled_token_ids(owner)
        .filter(|&id| game.object_view(id).has_subtype(subtype))
        .count()
}

#[test]
fn hostile_takeover_applies_distinct_base_changes_and_aria_spares_tokens() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hostile = put(&mut game, p, "Hostile Takeover", Zone::Hand);
    let aria = put(&mut game, p, "Incandescent Aria", Zone::Hand);
    let reduced = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let raised = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let devil = token(&mut game, p, 7236);
    let mut sweep = game.clone();
    cast(&mut sweep, aria, None);
    settle(&mut sweep);
    assert!(sweep.on_battlefield(devil));
    assert_eq!(sweep.object_view(devil).damage, 0);
    assert_eq!(sweep.object_view(reduced).zone, Zone::Graveyard);

    // Use an ordinary nontriggering token in the damage-order check.
    game.move_object(devil, Zone::Exile);
    let spirit = token(&mut game, p, 5618);
    act(&mut game, Action::AnnounceCast { card: hostile });
    act(&mut game, target(reduced));
    reject(&mut game, target(reduced));
    act(&mut game, target(raised));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(reduced).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(spirit));
    assert_eq!(stats(&game, raised), (4, 4));
    assert_eq!(game.object_view(raised).damage, 3);
}

#[test]
fn jetmir_stacks_each_live_threshold_and_jinnie_replaces_the_whole_treasure_event() {
    let p = Player::P0;
    let mut game = scenario(p);
    let jetmir = put(&mut game, p, "Jetmir, Nexus of Revels", Zone::Battlefield);
    let jinnie = put(
        &mut game,
        p,
        "Jinnie Fay, Jetmir's Second",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, jetmir), (5, 4));
    assert_eq!(stats(&game, jinnie), (3, 3));
    for count in 3..=9 {
        let id = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        assert_eq!(stats(&game, id), (2 + count / 3, 2));
        let keywords = game.keywords(id);
        assert!(keywords.contains(Keywords::VIGILANCE));
        assert_eq!(keywords.contains(Keywords::TRAMPLE), count >= 6);
        assert_eq!(keywords.contains(Keywords::DOUBLE_STRIKE), count >= 9);
    }
    let stimulus = put(&mut game, p, "Stimulus Package", Zone::Hand);
    cast(&mut game, stimulus, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(count_subtype(&declined, p, "Treasure"), 2);
    for (recipe, body, keyword) in [
        (7237, (2, 2), Keywords::HASTE),
        (7238, (3, 1), Keywords::VIGILANCE),
    ] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseToken {
                token: Card::from_catalogue_id(recipe),
            },
        );
        let replacements: Vec<_> = branch.controlled_token_ids(p).collect();
        assert_eq!(replacements.len(), 2);
        for id in replacements {
            assert_eq!(branch.object_view(id).card, Card::from_catalogue_id(recipe));
            assert_eq!(stats(&branch, id), (body.0 + 3, body.1));
            assert!(branch.keywords(id).contains(keyword));
        }
    }
}

#[test]
fn jetmirs_fixer_takes_the_treasure_receipt_and_stimulus_sacrifices_a_treasure() {
    let p = Player::P0;
    let mut game = scenario(p);
    let fixer = put(&mut game, p, "Jetmir's Fixer", Zone::Battlefield);
    let package = put(&mut game, p, "Stimulus Package", Zone::Battlefield);
    let a = token(&mut game, p, 5302);
    let b = token(&mut game, p, 5302);
    let mut ordinary = game.clone();
    activate(&mut ordinary, fixer, 0);
    settle(&mut ordinary);
    assert_eq!(stats(&ordinary, fixer), (3, 3));
    assert_eq!(ordinary.counter_count(fixer, CounterKind::PlusOne), 0);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana {
        card, production: [0, 0, 0, 1, 0, 0], ..
    } if *card == a)
    });
    activate(&mut game, fixer, 0);
    settle(&mut game);
    assert_eq!(game.counter_count(fixer, CounterKind::PlusOne), 1);

    announce_ability(&mut game, package, 0);
    let object = game.object_ref(b);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(count_subtype(&game, p, "Treasure"), 0);
    assert_eq!(count_subtype(&game, p, "Citizen"), 1);
}

#[test]
fn lagrella_returns_exact_creatures_to_owners_and_soul_benefits_indestructible_targets() {
    let p = Player::P0;
    let mut game = scenario(p);
    let lagrella = put(&mut game, p, "Lagrella, the Magpie", Zone::Hand);
    let soul = put(&mut game, p, "Soul of Emancipation", Zone::Hand);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let own_second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, lagrella, None);
    pass_pair(&mut game);
    act(&mut game, target(own));
    reject(&mut game, target(own_second));
    act(&mut game, target(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(game.object_view(enemy).zone, Zone::Exile);
    game.move_object(lagrella, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert!(game.on_battlefield(own));
    assert!(game.on_battlefield(enemy));
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);

    game.state.objects[enemy as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    cast(&mut game, soul, None);
    pass_pair(&mut game);
    reject(&mut game, target(soul));
    act(&mut game, target(own));
    act(&mut game, target(enemy));
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    assert!(!game.on_battlefield(own));
    assert!(game.on_battlefield(enemy));
    assert_eq!(count_subtype(&game, p, "Angel"), 1);
    assert_eq!(count_subtype(&game, p.other(), "Angel"), 1);
}

#[test]
fn lord_xander_discards_mills_and_sacrifices_each_rounded_down() {
    let p = Player::P0;
    let enemy = p.other();
    let mut game = scenario(p);
    let xander = put(&mut game, p, "Lord Xander, the Collector", Zone::Hand);
    let discarded = put(&mut game, enemy, "Forest", Zone::Hand);
    put(&mut game, enemy, "Island", Zone::Hand);
    put(&mut game, enemy, "Island", Zone::Hand);
    let land = put(&mut game, enemy, "Forest", Zone::Battlefield);
    let creature = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
    cast(&mut game, xander, None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Player(enemy));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(enemy));
    act(&mut game, Action::Discard { card: discarded });
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    game.state.objects[xander as usize].summoning_sick = false;
    let before = game.state.players[enemy.index()].library.len();
    attack(&mut game, &[xander]);
    settle(&mut game);
    assert_eq!(
        game.state.players[enemy.index()].library.len(),
        before.div_ceil(2)
    );
    game.move_object(xander, Zone::Graveyard);
    game.prepare_triggers();
    choose_target(&mut game, Target::Player(enemy));
    pass_pair(&mut game);
    let land_ref = game.object_ref(land);
    reject(&mut game, Action::Sacrifice { object: land_ref });
    let creature_ref = game.object_ref(creature);
    act(
        &mut game,
        Action::Sacrifice {
            object: creature_ref,
        },
    );
    assert!(game.on_battlefield(other));
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn maestros_charm_privately_picks_one_then_resolves_both_other_modes() {
    let p = Player::P0;
    for mode in 0..3 {
        let mut game = scenario(p);
        let charm = put(&mut game, p, "Maestros Charm", Zone::Hand);
        let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let picked = put(&mut game, p, "Opt", Zone::Library);
        let discarded = put(&mut game, p, "Shock", Zone::Library);
        cast_mode(
            &mut game,
            charm,
            mode,
            (mode == 2).then_some(Target::Card(victim)),
        );
        if mode == 0 {
            pass_pair(&mut game);
            assert!(game.observe(p).library_selection.is_some());
            assert!(
                game.observe(p.other())
                    .library_selection
                    .as_ref()
                    .is_none_or(|state| state.candidates.is_empty())
            );
            act(&mut game, Action::SelectLibrary { card: picked });
            if game
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
            {
                act(&mut game, Action::FinishLibrarySelection);
            }
            assert_eq!(game.object_view(picked).zone, Zone::Hand);
            assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
        } else {
            settle(&mut game);
            if mode == 1 {
                assert_eq!(game.state.players[p.index()].life, 23);
                assert_eq!(game.state.players[p.other().index()].life, 17);
            } else {
                assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn ognis_and_the_diabolist_check_haste_and_current_devil_tokens() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ognis = put(&mut game, p, "Ognis, the Dragon's Lash", Zone::Battlefield);
    let demon = put(&mut game, p, "Maestros Diabolist", Zone::Battlefield);
    let unrelated = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    assert!(
        game.keywords(demon)
            .contains(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    );
    let mut token_already = game.clone();
    token(&mut token_already, p, 7236);
    attack(&mut token_already, &[demon]);
    settle(&mut token_already);
    assert_eq!(count_subtype(&token_already, p, "Devil"), 1);
    assert_eq!(count_subtype(&token_already, p, "Treasure"), 1);
    attack(&mut game, &[ognis, demon, unrelated]);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(count_subtype(&game, p, "Devil"), 1);
    assert_eq!(count_subtype(&game, p, "Treasure"), 2);
    for id in game.controlled_token_ids(p) {
        assert!(game.object_view(id).tapped);
    }
}

#[test]
fn metropolis_and_rigo_draw_once_for_their_matching_attack_groups_and_orfeo_targets_any_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let angel = put(&mut game, p, "Metropolis Angel", Zone::Battlefield);
    let rigo = put(&mut game, p, "Rigo, Streetwise Mentor", Zone::Hand);
    announce_hybrid(&mut game, rigo);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(rigo, CounterKind::Shield), 1);
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    let orfeo = put(&mut game, p, "Mr. Orfeo, the Boulder", Zone::Battlefield);
    let a = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let b = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(a, CounterKind::Time, 1);
    game.add_counter(b, CounterKind::Shield, 1);
    attack(&mut game, &[a, b]);
    for _ in 0..8 {
        if game.legal_actions().contains(&target(enemy)) {
            act(&mut game, target(enemy));
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(stats(&game, enemy), (6, 3));
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    assert!(!game.object_view(orfeo).tapped);
}

#[test]
fn maestros_ascendancy_sacrifices_a_creature_casts_once_and_exiles_the_spell() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Maestros Ascendancy", Zone::Battlefield);
    let payer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second_payer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, p, "Shock", Zone::Graveyard);
    let second = put(&mut game, p, "Shock", Zone::Graveyard);
    let source_ref = game.object_ref(source);
    let route = |card| Action::AnnounceSourceGraveyard {
        card,
        source: source_ref,
        play_kind: SourcePlayKind::GraveyardCastSacrificeCreature,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    act(&mut game, route(first));
    choose_target(&mut game, Target::Player(p.other()));
    act(&mut game, Action::BeginOrderedCosts);
    let clause = |game: &Game, want: CastCostClause| {
        game.observe(p)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == want && !row.paid)
            .unwrap() as u16
    };
    let sacrifice = clause(&game, CastCostClause::OriginSacrificeCreature(None));
    act(&mut game, Action::ChooseCastCost { clause: sacrifice });
    let object = game.object_ref(payer);
    act(&mut game, Action::ChooseAdditionalCost { object });
    let mana = clause(&game, CastCostClause::Mana);
    act(&mut game, Action::ChooseCastCost { clause: mana });
    pay(&mut game);
    assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert!(game.on_battlefield(second_payer));
    reject(&mut game, route(second));
}

#[test]
fn meeting_of_the_five_restricts_both_the_exile_cohort_and_its_ten_mana() {
    let p = Player::P0;
    let mut game = scenario(p);
    let meeting = put(&mut game, p, "Meeting of the Five", Zone::Hand);
    let three = put(&mut game, p, "Maestros Charm", Zone::Library);
    let two = put(&mut game, p, "Tainted Indulgence", Zone::Library);
    game.state.players[p.index()].mana = [1, 1, 1, 1, 1, 3];
    cast(&mut game, meeting, None);
    settle(&mut game);
    assert_eq!(game.object_view(three).zone, Zone::Exile);
    assert_eq!(game.object_view(two).zone, Zone::Exile);
    assert_eq!(game.state.players[p.index()].mana, [2, 2, 2, 2, 2, 0]);
    reject(&mut game, Action::AnnounceExile { card: two });
    act(&mut game, Action::AnnounceExile { card: three });
    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 17);
}

#[test]
fn nimble_larcenist_chooses_an_eligible_card_from_the_public_hand() {
    let p = Player::P0;
    let mut game = scenario(p);
    let larcenist = put(&mut game, p, "Nimble Larcenist", Zone::Hand);
    let artifact = put(&mut game, p.other(), "Candy Trail", Zone::Hand);
    let creature = put(&mut game, p.other(), "Bear Cub", Zone::Hand);
    cast(&mut game, larcenist, None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Player(p.other()));
    pass_pair(&mut game);
    assert!(
        game.observe(p)
            .known_hand
            .contains(&game.object_ref(creature))
    );
    let wrong = game.object_ref(creature);
    reject(
        &mut game,
        Action::ChooseHandCard {
            object: Some(wrong),
        },
    );
    let object = game.object_ref(artifact);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert!(game.keywords(larcenist).contains(Keywords::FLYING));
}

#[test]
fn ob_nixilis_copies_with_its_paid_loyalty_and_all_three_activations_use_printed_values() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ob = put(&mut game, p, "Ob Nixilis, the Adversary", Zone::Hand);
    let payer = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: ob });
    act(&mut game, Action::ChooseCasualty { pay: true });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    let slot = |game: &Game, want: CastCostClause| {
        game.observe(p)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == want && !row.paid)
            .unwrap() as u16
    };
    let clause = slot(&game, CastCostClause::Casualty(0));
    act(&mut game, Action::ChooseCastCost { clause });
    let object = game.object_ref(payer);
    act(&mut game, Action::PayCasualty { object });
    settle(&mut game);
    let [copy] = game
        .controlled_token_ids(p)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert!(!game.object_view(copy).is_legendary());
    assert!(game.object_view(ob).is_legendary());
    assert_eq!(game.counter_count(copy, CounterKind::Loyalty), 3);
    activate(&mut game, copy, 1);
    settle(&mut game);
    assert_eq!(count_subtype(&game, p, "Devil"), 1);
    activate(&mut game, ob, 0);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.state.players[p.other().index()].life, 18);

    let mut ultimate = scenario(p);
    let ob = put(
        &mut ultimate,
        p,
        "Ob Nixilis, the Adversary",
        Zone::Battlefield,
    );
    ultimate.add_counter(ob, CounterKind::Loyalty, 8);
    announce_ability(&mut ultimate, ob, 2);
    choose_target(&mut ultimate, Target::Player(p.other()));
    pay(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(ultimate.state.players[p.other().index()].life, 13);
    assert_eq!(
        ultimate.state.players[p.other().index()].cards_drawn_this_turn,
        7
    );
}

#[test]
fn obscura_ascendancy_matches_cast_mana_value_and_counts_five_for_the_lord_bonus() {
    let p = Player::P0;
    let mut game = scenario(p);
    let enchantment = put(&mut game, p, "Obscura Ascendancy", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.counter_count(enchantment, CounterKind::Soul), 1);
    let [spirit] = game
        .controlled_token_ids(p)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert!(game.object_view(spirit).has_subtype("Spirit"));
    assert!(game.keywords(spirit).contains(Keywords::FLYING));
    assert_eq!(stats(&game, spirit), (2, 2));
    game.add_counter(enchantment, CounterKind::Soul, 4);
    assert_eq!(stats(&game, spirit), (5, 5));
}

#[test]
fn obscura_charm_returns_multicolor_tapped_counters_a_spell_and_destroys_a_small_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Obscura Charm", Zone::Hand);
    let third = put(&mut game, p, "Obscura Charm", Zone::Hand);
    let grave = put(&mut game, p, "Jetmir's Fixer", Zone::Graveyard);
    let mono = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let small = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: first });
    act(&mut game, Action::ChooseMode { mode: 0 });
    reject(&mut game, target(mono));
    act(&mut game, target(grave));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(grave).tapped);
    act(&mut game, Action::AnnounceCast { card: third });
    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(&mut game, target(large));
    act(&mut game, target(small));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);

    let mut response = scenario(p.other());
    let charm = put(&mut response, p, "Obscura Charm", Zone::Hand);
    let spell = put(&mut response, p.other(), "Shock", Zone::Hand);
    cast(&mut response, spell, Some(Target::Player(p)));
    act(&mut response, Action::Pass);
    cast_mode(&mut response, charm, 1, Some(Target::Spell(spell)));
    settle(&mut response);
    assert_eq!(response.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(response.state.players[p.index()].life, 20);
}

#[test]
fn interceptor_connives_before_choosing_the_spell_and_toluz_links_discarded_cards() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let interceptor = put(&mut game, p, "Obscura Interceptor", Zone::Hand);
    let spell = put(&mut game, p.other(), "Shock", Zone::Hand);
    let discard = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p)));
    act(&mut game, Action::Pass);
    cast(&mut game, interceptor, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.keywords(interceptor).contains(Keywords::LIFELINK));
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.counter_count(interceptor, CounterKind::PlusOne), 1);
    choose_target(&mut game, Target::Spell(spell));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].life, 20);

    let mut clone = scenario(p);
    let toluz = put(&mut clone, p, "Toluz, Clever Conductor", Zone::Hand);
    let discard = put(&mut clone, p, "Opt", Zone::Hand);
    announce_hybrid(&mut clone, toluz);
    pay(&mut clone);
    pass_pair(&mut clone);
    pass_pair(&mut clone);
    act(&mut clone, Action::Discard { card: discard });
    settle(&mut clone);
    assert_eq!(clone.object_view(discard).zone, Zone::Exile);
    assert_eq!(clone.counter_count(toluz, CounterKind::PlusOne), 1);
    clone.move_object(toluz, Zone::Graveyard);
    clone.prepare_triggers();
    settle(&mut clone);
    assert_eq!(clone.object_view(discard).zone, Zone::Hand);
}

#[test]
fn masked_bandits_grant_on_thran_portal_pays_one_life_for_black() {
    let p = Player::P0;
    let mut g = scenario(p);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let portal = put(&mut g, p, "Thran Portal", Zone::Hand);
    act(&mut g, Action::PlayLand { card: portal });
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::BasicLandType(BasicLandType::Forest),
        },
    );
    let bandits = put(&mut g, p, "Masked Bandits", Zone::Hand);
    announce_ability(&mut g, bandits, 0);
    act(&mut g, target(portal));
    pay(&mut g);
    settle(&mut g);
    g.state.players[0].mana = [0; 6];
    let card = put(&mut g, p, "Tenacious Underdog", Zone::Hand);
    let cast = Action::AnnounceCast { card };
    let grantor = g.object_ref(bandits);
    let production = [0, 0, 1, 0, 0, 0];
    let granted = Action::AnnounceGrantedMana {
        card: portal,
        grantor,
        production,
    };
    assert!(g.legal_actions().contains(&granted));
    let mut unable = g.clone();
    unable.state.players[0].life = 0;
    assert!(!unable.legal_actions().contains(&cast));
    assert!(g.legal_actions().contains(&cast));
    act(&mut g, cast);
    reject(
        &mut g,
        Action::TapGrantedMana {
            card: portal,
            grantor,
            production,
        },
    );
    let before = g.snapshot();
    let mut by_index = g.clone();
    let actions = g.legal_actions();
    let index = actions
        .iter()
        .position(|a| *a == granted)
        .expect("granted mana with a life cost");
    by_index.apply_index(p, by_index.revision(), index).unwrap();
    act(&mut g, granted);
    assert_eq!(by_index.snapshot(), g.snapshot());
    pay(&mut g);
    assert!(g.object_view(portal).tapped);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].mana, production);
    act(&mut g, Action::TapMana { card: forest });
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    g.restore(&before).unwrap();
    assert!(!g.object_view(portal).tapped);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn masked_bandits_grant_never_spreads_to_an_identical_forest() {
    let p = Player::P0;
    for granted in [0, 1] {
        let mut game = scenario(p);
        let forests = [
            put(&mut game, p, "Forest", Zone::Battlefield),
            put(&mut game, p, "Forest", Zone::Battlefield),
        ];
        let source = put(&mut game, p, "Masked Bandits", Zone::Hand);
        announce_ability(&mut game, source, 0);
        act(&mut game, target(forests[granted]));
        pay(&mut game);
        settle(&mut game);
        game.state.players[p.index()].mana = [0; 6];
        let cost = |black| funding::FundingGoal {
            actor: p,
            required: [0, 0, black, 0, 0, 0],
            generic: 2 - black,
            reserve: None,
            source: None,
        };
        assert!(game.can_fund(cost(1)));
        assert!(!game.can_fund(cost(2)));
        let one = put(&mut game, p, "Tenacious Underdog", Zone::Hand);
        let two = put(&mut game, p, "Murder", Zone::Hand);
        put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        let bad = Action::AnnounceCast { card: two };
        reject(&mut game, bad.clone());
        assert!(!game.legal_actions().contains(&bad));
        game.state.players[p.index()].mana = [0; 6];
        act(&mut game, Action::AnnounceCast { card: one });
        let black = |card| Action::TapGrantedMana {
            card,
            grantor: game.object_ref(source),
            production: [0, 0, 1, 0, 0, 0],
        };
        let legal = black(forests[granted]);
        let other = black(forests[1 - granted]);
        reject(&mut game, other);
        act(&mut game, legal);
        act(
            &mut game,
            Action::TapMana {
                card: forests[1 - granted],
            },
        );
        pay(&mut game);
    }
}

#[test]
fn spara_family_fixers_grant_their_exact_mana_sets_and_pay_for_the_exact_exile() {
    let p = Player::P0;
    for (name, mask) in [
        ("Masked Bandits", 28),
        ("Rakish Revelers", 25),
        ("Shattered Seraph", 7),
        ("Spara's Adjudicators", 19),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, "Forest", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let source = put(&mut game, p, name, Zone::Hand);
        announce_ability(&mut game, source, 0);
        act(&mut game, target(land));
        pay(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Exile);
        settle(&mut game);
        let exact = game.object_ref(source);
        for color in 0..6 {
            let mut production = [0; 6];
            production[color] = 1;
            let action = Action::TapGrantedMana {
                card: land,
                grantor: exact,
                production,
            };
            assert_eq!(
                game.legal_actions().contains(&action),
                mask & (1 << color) != 0,
                "{name} produces {color}"
            );
        }
        act(&mut game, Action::AnnounceExile { card: source });
        pay(&mut game);
        pass_pair(&mut game);
        assert!(game.on_battlefield(source));
        if name == "Spara's Adjudicators" {
            act(&mut game, target(enemy));
        }
        settle(&mut game);
        match name {
            "Masked Bandits" => assert!(
                game.keywords(source)
                    .contains(Keywords::MENACE.union(Keywords::VIGILANCE))
            ),
            "Rakish Revelers" => assert_eq!(count_subtype(&game, p, "Citizen"), 1),
            "Shattered Seraph" => assert_eq!(game.state.players[p.index()].life, 23),
            _ => {
                game.state.active = p.other();
                game.state.priority = p.other();
                game.state.step = Step::Attackers;
                game.state.pending = Pending::Attackers;
                reject(&mut game, Action::Attack { card: enemy });
            }
        }
        assert!(!game.legal_actions().iter().any(
            |action| matches!(action, Action::TapGrantedMana { grantor, .. } if *grantor == exact)
        ));
    }
}

#[test]
fn pegasus_checks_actual_entry_history_when_its_trigger_resolves_and_queza_drains_on_draw() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pegasus = put(&mut game, p, "Park Heights Pegasus", Zone::Battlefield);
    let queza = put(&mut game, p, "Queza, Augur of Agonies", Zone::Battlefield);
    assert!(
        game.keywords(pegasus)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    for _ in 0..2 {
        let creature = put(&mut game, p, "Bear Cub", Zone::Exile);
        game.move_object(creature, Zone::Battlefield);
        game.move_object(creature, Zone::Graveyard);
    }
    attack(&mut game, &[pegasus]);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    for _ in 0..10 {
        if game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Player(p.other()),
        }) {
            choose_target(&mut game, Target::Player(p.other()));
            break;
        }
        act(&mut game, Action::Pass);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    assert_eq!(game.state.players[p.index()].life, 21);
    assert!(game.on_battlefield(queza));
}

#[test]
fn raffine_samples_only_current_attackers_and_counts_each_nonland_discard() {
    let p = Player::P0;
    let mut game = scenario(p);
    let raffine = put(&mut game, p, "Raffine, Scheming Seer", Zone::Battlefield);
    let a = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, p, "Opt", Zone::Hand);
    let second = put(&mut game, p, "Shock", Zone::Hand);
    assert!(game.keywords(raffine).contains(Keywords::FLYING));
    attack(&mut game, &[a, b]);
    reject(&mut game, target(raffine));
    act(&mut game, target(a));
    let mut fewer = game.clone();
    let removed = fewer.object_ref(b);
    fewer.remove_from_combat(b, removed);
    pass_pair(&mut fewer);
    assert_eq!(fewer.state.players[p.index()].cards_drawn_this_turn, 1);
    act(&mut fewer, Action::Discard { card: first });
    assert_eq!(fewer.counter_count(a, CounterKind::PlusOne), 1);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Discard { card: first });
    act(&mut game, Action::Discard { card: second });
    assert_eq!(game.counter_count(a, CounterKind::PlusOne), 2);
}

#[test]
fn riveteers_ascendancy_resolves_only_one_accepted_return_and_charm_has_three_modes() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Riveteers Ascendancy", Zone::Battlefield);
    let first = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let a = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let b = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    game.sacrifice_batch(&[(p, first)]);
    game.prepare_triggers();
    act(&mut game, target(a));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.object_view(a).tapped);
    game.sacrifice_batch(&[(p, second)]);
    game.prepare_triggers();
    if game.legal_actions().contains(&target(b)) {
        act(&mut game, target(b));
    }
    settle(&mut game);
    assert_eq!(game.object_view(b).zone, Zone::Graveyard);

    for mode in 0..3 {
        let mut g = scenario(p);
        let charm = put(&mut g, p, "Riveteers Charm", Zone::Hand);
        let less = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let most = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let grave = put(&mut g, p.other(), "Opt", Zone::Graveyard);
        let top = put(&mut g, p, "Mountain", Zone::Library);
        cast_mode(
            &mut g,
            charm,
            mode,
            (mode != 1).then_some(Target::Player(p.other())),
        );
        if mode == 0 {
            pass_pair(&mut g);
            let object = g.object_ref(less);
            reject(&mut g, Action::Sacrifice { object });
            let object = g.object_ref(most);
            act(&mut g, Action::Sacrifice { object });
            assert_eq!(g.object_view(most).zone, Zone::Graveyard);
        } else {
            settle(&mut g);
            if mode == 1 {
                assert_eq!(g.object_view(top).zone, Zone::Exile);
                act(&mut g, Action::PlayLand { card: top });
                assert!(g.on_battlefield(top));
            } else {
                assert_eq!(g.object_view(grave).zone, Zone::Exile);
            }
        }
    }
}

#[test]
fn rocco_searches_a_creature_at_most_the_chosen_x_only_after_casting() {
    let p = Player::P0;
    let mut game = scenario(p);
    let rocco = put(&mut game, p, "Rocco, Cabaretti Caterer", Zone::Hand);
    let bear = put(&mut game, p, "Bear Cub", Zone::Library);
    let small = put(&mut game, p, "Llanowar Elves", Zone::Library);
    let large = put(&mut game, p, "Hill Giant", Zone::Library);
    let mut not_cast = game.clone();
    not_cast.move_object(rocco, Zone::Battlefield);
    not_cast.prepare_triggers();
    assert!(not_cast.state.stack.is_empty());
    act(&mut game, Action::AnnounceCast { card: rocco });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: large });
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: small })
    );
    act(&mut game, Action::ChooseSearch { card: bear });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert!(game.on_battlefield(bear));
}

#[test]
fn scheming_fence_choice_disables_the_donor_and_inherits_mana() {
    let p = Player::P0;
    let mut game = scenario(p);
    let donor = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let fence = put(&mut game, p, "Scheming Fence", Zone::Hand);
    assert_eq!(mana_outputs(&game, donor).len(), 1);
    cast(&mut game, fence, None);
    pass_pair(&mut game);
    let value = EntryChoiceValue::Object(game.object_ref(forest));
    reject(&mut game, Action::ChooseEntryValue { value });
    let mut declined = game.clone();
    act(
        &mut declined,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Declined,
        },
    );
    assert_eq!(mana_outputs(&declined, donor).len(), 1);
    let value = EntryChoiceValue::Object(game.object_ref(donor));
    act(&mut game, Action::ChooseEntryValue { value });
    observe_inherited_mana(&mut game, p, fence, donor);
}

fn observe_inherited_mana(game: &mut Game, p: Player, fence: CardId, donor: CardId) {
    assert!(mana_outputs(game, donor).is_empty());
    game.state.objects[fence as usize].summoning_sick = false;
    let before = game.state.players[p.index()].mana[4];
    let source = game.object_ref(fence);
    choose(game, |action| {
        matches!(
            action,
            Action::AnnounceInheritedMana {
                source: borrower,
                production: [0, 0, 0, 0, 1, 0],
                ..
            } if *borrower == source
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    assert_eq!(game.state.players[p.index()].mana[4], before + 1);
    assert!(game.object_view(fence).tapped);
}

#[test]
fn security_rhox_alternative_requires_treasure_mana_in_both_color_slots() {
    let p = Player::P0;
    let mut game = scenario(p);
    let rhox = put(&mut game, p, "Security Rhox", Zone::Hand);
    let first = token(&mut game, p, 5302);
    let second = token(&mut game, p, 5302);
    let route = Action::AnnounceCastWithTreasureAlternative {
        object: game.object_ref(rhox),
        face: CastFace::Normal,
        cost: ManaCost {
            generic: 0,
            colored: [0, 0, 0, 1, 1, 0],
        },
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let mut ordinary = game.clone();
    ordinary.move_object(first, Zone::Exile);
    ordinary.move_object(second, Zone::Exile);
    reject(&mut ordinary, route.clone());
    act(&mut game, route);
    for (source, mana) in [(first, [0, 0, 0, 1, 0, 0]), (second, [0, 0, 0, 0, 1, 0])] {
        choose(&mut game, |action| {
            matches!(action, Action::ActivateMana {
            card, production, ..
        } if (*card, *production) == (source, mana))
        });
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, rhox), (5, 4));
    assert!(!game.on_battlefield(first));
    assert!(!game.on_battlefield(second));
}

#[test]
fn distinct_graveyard_mana_values_control_newsie_infiltrator_and_tainted_indulgence() {
    let p = Player::P0;
    let mut game = scenario(p);
    let newsie = put(&mut game, p, "Snooping Newsie", Zone::Hand);
    let infiltrator = put(&mut game, p, "Syndicate Infiltrator", Zone::Battlefield);
    let indulgence = put(&mut game, p, "Tainted Indulgence", Zone::Hand);
    let discard = put(&mut game, p, "Shock", Zone::Hand);
    for name in ["Forest", "Opt", "Bear Cub", "Inspiring Overseer"] {
        put(&mut game, p, name, Zone::Graveyard);
    }
    let next = put(&mut game, p, "Forest", Zone::Library);
    cast(&mut game, newsie, None);
    settle(&mut game);
    assert_eq!(game.object_view(next).zone, Zone::Graveyard);
    assert!(!game.keywords(newsie).contains(Keywords::LIFELINK));
    assert_eq!(stats(&game, infiltrator), (3, 3));

    let mut fewer = game.clone();
    cast(&mut fewer, indulgence, None);
    pass_pair(&mut fewer);
    act(&mut fewer, Action::Discard { card: discard });
    assert_eq!(fewer.object_view(discard).zone, Zone::Graveyard);
    let fourth = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    assert!(game.keywords(newsie).contains(Keywords::LIFELINK));
    assert!(game.keywords(infiltrator).contains(Keywords::FLYING));
    assert_eq!(stats(&game, newsie), (3, 3));
    assert_eq!(stats(&game, infiltrator), (5, 5));
    cast(&mut game, indulgence, None);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
    game.move_object(fourth, Zone::Exile);
    assert_eq!(stats(&game, newsie), (2, 2));
    assert_eq!(stats(&game, infiltrator), (3, 3));
}

#[test]
fn unleash_carries_the_excess_limit_and_void_rend_ignores_a_counterspell() {
    let p = Player::P0;
    let mut game = scenario(p);
    let unleash = put(&mut game, p, "Unleash the Inferno", Zone::Hand);
    let victim = put(
        &mut game,
        p.other(),
        "Queza, Augur of Agonies",
        Zone::Battlefield,
    );
    let eligible = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    let too_expensive = put(&mut game, p.other(), "Brass Knuckles", Zone::Battlefield);
    cast(&mut game, unleash, Some(Target::Card(victim)));
    pass_pair(&mut game);
    reject(&mut game, target(too_expensive));
    act(&mut game, target(eligible));
    settle(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Graveyard);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let rend = put(&mut game, p, "Void Rend", Zone::Hand);
    let counter = put(&mut game, p.other(), "Negate", Zone::Hand);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: rend });
    reject(&mut game, target(land));
    act(&mut game, target(too_expensive));
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(rend)));
    settle(&mut game);
    assert_eq!(game.object_view(too_expensive).zone, Zone::Graveyard);
}

#[test]
fn ziatora_uses_sacrificed_power_and_envoy_keeps_a_declined_private_top_card() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ziatora = put(&mut game, p, "Ziatora, the Incinerator", Zone::Battlefield);
    let victim = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    assert!(game.keywords(ziatora).contains(Keywords::FLYING));
    game.begin_step(Step::End);
    game.prepare_triggers();
    pass_pair(&mut game);
    let object = game.object_ref(victim);
    if game
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        act(&mut game, Action::ChooseOptional { accept: true });
    }
    act(&mut game, Action::Sacrifice { object });
    choose_target(&mut game, Target::Player(p.other()));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    assert_eq!(count_subtype(&game, p, "Treasure"), 3);

    let mut free = scenario(p);
    let envoy = put(&mut free, p, "Ziatora's Envoy", Zone::Battlefield);
    let hand_envoy = put(&mut free, p, "Ziatora's Envoy", Zone::Hand);
    let top = put(&mut free, p, "Ob Nixilis, the Adversary", Zone::Library);
    assert!(free.keywords(envoy).contains(Keywords::TRAMPLE));
    let object = free.object_ref(hand_envoy);
    assert!(
        free.legal_actions()
            .contains(&Action::AnnounceBlitz { object })
    );
    attack(&mut free, &[envoy]);
    for _ in 0..24 {
        if free
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            break;
        }
        choose(&mut free, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    assert!(free.observe(p).library_cast_look.is_some());
    assert!(free.observe(p.other()).library_cast_look.is_none());
    act(&mut free, Action::FinishResolutionCasts);
    assert_eq!(free.object_view(top).zone, Zone::Hand);
}

fn announce_hybrid(game: &mut Game, card: CardId) {
    act(game, Action::AnnounceCast { card });
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
}

#[test]
fn each_printed_hybrid_payment_can_fund_its_spell() {
    let p = Player::P0;
    for (name, payments) in [
        (
            "Jinnie Fay, Jetmir's Second",
            [
                [1, 0, 0, 0, 2, 0],
                [0, 0, 0, 1, 2, 0],
                [1, 0, 0, 1, 1, 0],
                [0, 0, 0, 0, 3, 0],
            ],
        ),
        (
            "Ognis, the Dragon's Lash",
            [
                [0, 0, 0, 2, 1, 1],
                [0, 0, 1, 2, 0, 1],
                [0, 0, 1, 1, 1, 1],
                [0, 0, 0, 3, 0, 1],
            ],
        ),
        (
            "Rigo, Streetwise Mentor",
            [
                [2, 1, 0, 0, 0, 0],
                [2, 0, 0, 0, 1, 0],
                [1, 1, 0, 0, 1, 0],
                [3, 0, 0, 0, 0, 0],
            ],
        ),
        (
            "Toluz, Clever Conductor",
            [
                [0, 2, 1, 0, 0, 0],
                [1, 2, 0, 0, 0, 0],
                [1, 1, 1, 0, 0, 0],
                [0, 3, 0, 0, 0, 0],
            ],
        ),
    ] {
        for payment in payments {
            let mut game = scenario(p);
            let card = put(&mut game, p, name, Zone::Hand);
            let announce = Action::AnnounceCast { card };
            game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
            reject(&mut game, announce.clone());
            game.state.players[p.index()].mana = payment;
            announce_hybrid(&mut game, card);
            act(&mut game, Action::PayCosts { payment });
            assert_eq!(
                game.state.stack.last().unwrap().cast.unwrap().payment,
                payment,
                "{name}"
            );
            assert_eq!(game.state.players[p.index()].mana, [0; 6]);
            pass_pair(&mut game);
            assert!(game.on_battlefield(card), "{name}");
        }
    }
}

#[test]
fn ziatoras_envoy_gets_haste_and_a_death_draw_only_after_printed_blitz_payment() {
    let p = Player::P1;
    let mut game = scenario(p);
    let envoy = put(&mut game, p, "Ziatora's Envoy", Zone::Hand);
    let top = put(&mut game, p, "Opt", Zone::Library);
    let blitz = Action::AnnounceBlitz {
        object: game.object_ref(envoy),
    };
    game.state.players[p.index()].mana = [0, 0, 1, 1, 1, 1];
    reject(&mut game, blitz.clone());
    let mut normal = game.clone();
    cast(&mut normal, envoy, None);
    settle(&mut normal);
    assert!(!normal.keywords(envoy).contains(Keywords::HASTE));
    assert!(normal.observe(p).delayed_sacrifices.is_empty());
    normal.move_object(envoy, Zone::Graveyard);
    normal.prepare_triggers();
    settle(&mut normal);
    assert_eq!(normal.object_view(top).zone, Zone::Library);

    let blitz_payment = [0, 0, 1, 1, 1, 2];
    game.state.players[p.index()].mana = blitz_payment;
    act(&mut game, blitz);
    act(
        &mut game,
        Action::PayCosts {
            payment: blitz_payment,
        },
    );
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Blitz
    );
    settle(&mut game);
    assert!(
        game.keywords(envoy)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    assert_eq!(
        game.observe(p).delayed_sacrifices[0].tokens,
        [game.object_ref(envoy)]
    );
    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::DelayedSacrifice
    );
    settle(&mut game);
    assert_eq!(game.object_view(envoy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}
