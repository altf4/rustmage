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
    let mut outputs: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| {
            let Action::ActivateMana {
                card: source,
                production,
                ..
            } = action
            else {
                return None;
            };
            if source != card {
                return None;
            }
            assert_eq!(production.iter().sum::<u32>(), 1);
            Some((
                production.iter().position(|amount| *amount == 1).unwrap(),
                action,
            ))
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
    equip(&mut game, arc, 1, bearer);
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
    let first = put(&mut game, p, "Queza, Augur of Agonies", Zone::Battlefield);
    put(&mut game, p, "Jetmir's Fixer", Zone::Battlefield);
    assert!(game.keywords(bookcase).contains(Keywords::DEFENDER));
    announce_ability(&mut game, bookcase, 0);
    act(&mut game, target(butler));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(bookcase).tapped);
    assert!(game.keywords(butler).contains(Keywords::CANT_BE_BLOCKED));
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
