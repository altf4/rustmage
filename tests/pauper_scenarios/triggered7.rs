//! Intervening if, conditions checked only at resolution, and scaled triggers.
use crate::flows::{advance, attack, resolve, start_step, tokens};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn colored_and_typed_permanents_control_entry_triggers() {
    for (name, enabler) in [
        ("Apothecary Geist", "Woodland Changeling"),
        ("Lagonna-Band Elder", "Glorious Anthem"),
        ("Lamplighter of Selhoff", "Woodland Changeling"),
        ("Parasitic Strix", "Vampire Lacerator"),
        ("Rhox Meditant", "Bear Cub"),
        ("Sedraxis Alchemist", "Shimmerscale Drake"),
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            put(
                &mut g,
                if enabled { P } else { Q },
                enabler,
                Zone::Battlefield,
            );
            let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            play(&mut g, name);
            let target = match name {
                "Parasitic Strix" if enabled => Some(Target::Player(Q)),
                "Sedraxis Alchemist" if enabled => Some(Target::Card(foe)),
                _ => None,
            };
            triggered(&mut g, target.as_slice());
            match name {
                "Apothecary Geist" | "Lagonna-Band Elder" => assert_eq!(
                    g.state.players[P.index()].life,
                    if enabled { 23 } else { 20 }
                ),
                "Parasitic Strix" => {
                    assert_eq!(
                        g.state.players[P.index()].life,
                        if enabled { 22 } else { 20 }
                    );
                    assert_eq!(
                        g.state.players[Q.index()].life,
                        if enabled { 18 } else { 20 }
                    );
                }
                "Sedraxis Alchemist" => assert_eq!(
                    g.object_view(foe).zone,
                    if enabled {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    }
                ),
                _ => {
                    assert_eq!(
                        g.state.players[P.index()].cards_drawn_this_turn,
                        u64::from(enabled)
                    );
                    assert_eq!(
                        g.state
                            .objects
                            .iter()
                            .filter(|o| o.zone == Zone::Hand)
                            .count(),
                        usize::from(enabled && name == "Rhox Meditant")
                    );
                }
            }
        }
    }
}

#[test]
fn metalcraft_needs_three_artifacts_even_at_resolution() {
    for name in [
        "Blade-Tribe Berserkers",
        "Bleak Coven Vampires",
        "Lumengrid Drake",
        "Screeching Silcaw",
    ] {
        for active in [true, false] {
            let mut g = scenario(P);
            let artifact = put(&mut g, P, "Manakin", Zone::Battlefield);
            for _ in 0..2 {
                put(&mut g, P, "Manakin", Zone::Battlefield);
            }
            let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let length = g.state.players[Q.index()].library.len();
            let id = if name == "Screeching Silcaw" {
                let id = put(&mut g, P, name, Zone::Battlefield);
                attack(&mut g, id);
                advance(&mut g, |g| g.state.step == Step::CombatDamage);
                id
            } else {
                let id = play(&mut g, name);
                pass_pair(&mut g);
                id
            };
            if name == "Bleak Coven Vampires" {
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Player(Q),
                    },
                );
            }
            if name == "Lumengrid Drake" {
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(foe),
                    },
                );
            }
            assert!(!g.state.stack.is_empty(), "{name}");
            if !active {
                g.move_object(artifact, Zone::Graveyard);
            }
            resolve(&mut g);
            match name {
                "Blade-Tribe Berserkers" => {
                    assert_eq!(stats(&g, id), if active { (6, 6) } else { (3, 3) });
                    assert_eq!(g.keywords(id).contains(Keywords::HASTE), active);
                }
                "Bleak Coven Vampires" => {
                    assert_eq!(
                        g.state.players[P.index()].life,
                        if active { 24 } else { 20 }
                    );
                    assert_eq!(
                        g.state.players[Q.index()].life,
                        if active { 16 } else { 20 }
                    );
                }
                "Lumengrid Drake" => assert_eq!(
                    g.object_view(foe).zone,
                    if active {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    }
                ),
                _ => assert_eq!(
                    g.state.players[Q.index()].library.len(),
                    length - if active { 4 } else { 0 }
                ),
            }
        }
    }
}

#[test]
fn gatekeepers_require_two_gates() {
    for name in [
        "Opal Lake Gatekeepers",
        "Saruli Gatekeepers",
        "Smelt-Ward Gatekeepers",
        "Ubul Sar Gatekeepers",
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            put(&mut g, P, "Azorius Guildgate", Zone::Battlefield);
            put(
                &mut g,
                if enabled { P } else { Q },
                "Boros Guildgate",
                Zone::Battlefield,
            );
            let foe = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
            g.state.objects[foe as usize].tapped = true;
            play(&mut g, name);
            let target =
                enabled && matches!(name, "Smelt-Ward Gatekeepers" | "Ubul Sar Gatekeepers");
            triggered(&mut g, target.then_some(Target::Card(foe)).as_slice());
            match name {
                "Opal Lake Gatekeepers" => assert_eq!(
                    g.state.players[P.index()].cards_drawn_this_turn,
                    u64::from(enabled)
                ),
                "Saruli Gatekeepers" => assert_eq!(
                    g.state.players[P.index()].life,
                    if enabled { 27 } else { 20 }
                ),
                "Smelt-Ward Gatekeepers" => {
                    assert_eq!(g.object_view(foe).controller, if enabled { P } else { Q });
                    assert_eq!(g.object_view(foe).tapped, !enabled);
                    assert_eq!(g.keywords(foe).contains(Keywords::HASTE), enabled);
                }
                _ => assert_eq!(stats(&g, foe), if enabled { (1, 2) } else { (3, 4) }),
            }
        }
    }
}

#[test]
fn raid_rewards_casts_after_an_attack() {
    for name in [
        "Deadeye Tormentor",
        "Mardu Skullhunter",
        "Mardu Warshrieker",
        "Shipwreck Looter",
    ] {
        for attacked in [false, true] {
            let mut g = scenario(P);
            let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let hand = put(&mut g, Q, "Mountain", Zone::Hand);
            if attacked {
                attack(&mut g, attacker);
                advance(&mut g, |g| g.state.step == Step::Main2);
            }
            g.state.players[P.index()].mana = [4; 6];
            let id = play(&mut g, name);
            g.state.players[P.index()].mana = [0; 6];
            let target = attacked && matches!(name, "Deadeye Tormentor" | "Mardu Skullhunter");
            triggered(&mut g, target.then_some(Target::Player(Q)).as_slice());
            assert_eq!(g.object_view(id).tapped, name == "Mardu Skullhunter");
            match name {
                "Mardu Warshrieker" => assert_eq!(
                    g.state.players[P.index()].mana,
                    if attacked { [1, 0, 1, 1, 0, 0] } else { [0; 6] }
                ),
                "Shipwreck Looter" => {
                    assert_eq!(
                        g.state.players[P.index()].cards_drawn_this_turn,
                        u64::from(attacked)
                    );
                    assert!(
                        g.state
                            .objects
                            .iter()
                            .all(|o| o.zone != Zone::Hand || o.owner != P)
                    );
                }
                _ => assert_eq!(
                    g.object_view(hand).zone,
                    if attacked {
                        Zone::Graveyard
                    } else {
                        Zone::Hand
                    }
                ),
            }
        }
    }
}

#[test]
fn morbid_and_revolt_count_different_departures() {
    for (name, token, revolt) in [
        ("Countless Gears Renegade", 5487, true),
        ("Silkweaver Elite", 0, true),
        ("Emissary of the Sleepless", 5342, false),
        ("Funnel-Web Recluse", 5296, false),
        ("Ulvenwald Bear", 0, false),
        ("Wakedancer", 5258, false),
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            let own = revolt == enabled;
            let departing = put(
                &mut g,
                if own { P } else { Q },
                "Bear Cub",
                Zone::Battlefield,
            );
            g.move_object(departing, if own { Zone::Hand } else { Zone::Graveyard });
            let id = play(&mut g, name);
            triggered(
                &mut g,
                (enabled && name == "Ulvenwald Bear")
                    .then_some(Target::Card(id))
                    .as_slice(),
            );
            match name {
                "Silkweaver Elite" => assert_eq!(
                    g.state.players[P.index()].cards_drawn_this_turn,
                    u64::from(enabled)
                ),
                "Ulvenwald Bear" => assert_eq!(
                    g.object_view(id).counters.plus_one,
                    if enabled { 2 } else { 0 }
                ),
                _ => assert_eq!(
                    tokens(&g, P, Card::from_catalogue_id(token)).len(),
                    usize::from(enabled),
                    "{name}"
                ),
            }
        }
    }
}

#[test]
fn hellbent_checks_hand_size() {
    for name in ["Headless Specter", "Slaughterhouse Bouncer"] {
        for empty in [false, true] {
            let mut g = scenario(P);
            if !empty {
                put(&mut g, P, "Forest", Zone::Hand);
            }
            let source = put(&mut g, P, name, Zone::Battlefield);
            let target = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
            let hand = put(&mut g, Q, "Island", Zone::Hand);
            if name == "Headless Specter" {
                attack(&mut g, source);
                advance(&mut g, |g| g.state.step == Step::CombatDamage);
                resolve(&mut g);
                assert_eq!(
                    g.object_view(hand).zone,
                    if empty { Zone::Graveyard } else { Zone::Hand }
                );
            } else {
                g.move_object(source, Zone::Graveyard);
                triggered(&mut g, empty.then_some(Target::Card(target)).as_slice());
                assert_eq!(stats(&g, target), if empty { (0, 1) } else { (3, 4) });
            }
        }
    }
}

#[test]
fn count_own_creature_cards_in_the_graveyard() {
    for (name, threshold) in [("Webweaver Changeling", 3), ("Pit Keeper", 4)] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            let card = put(&mut g, P, "Bear Cub", Zone::Graveyard);
            for _ in 2..threshold {
                put(&mut g, P, "Bear Cub", Zone::Graveyard);
            }
            put(
                &mut g,
                if enabled { P } else { Q },
                "Bear Cub",
                Zone::Graveyard,
            );
            put(&mut g, P, "Island", Zone::Graveyard);
            let source = play(&mut g, name);
            triggered(
                &mut g,
                (enabled && name == "Pit Keeper")
                    .then_some(Target::Card(card))
                    .as_slice(),
            );
            if name == "Pit Keeper" {
                assert_eq!(
                    g.object_view(card).zone,
                    if enabled { Zone::Hand } else { Zone::Graveyard }
                );
            } else {
                assert!(
                    g.has_subtype(source, "Giant") && g.keywords(source).contains(Keywords::REACH)
                );
                assert_eq!(
                    g.state.players[P.index()].life,
                    if enabled { 25 } else { 20 }
                );
            }
        }
    }
}

#[test]
fn attacking_depends_on_the_controlled_subtypes_and_power() {
    for name in [
        "Aurora Champion",
        "Bull-Rush Bruiser",
        "Sickle Dancer",
        "Tilonalli's Knight",
        "Sabertooth Outrider",
        "Stampeding Elk Herd",
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            let id = put(&mut g, P, name, Zone::Battlefield);
            let body = if matches!(name, "Sabertooth Outrider" | "Stampeding Elk Herd") {
                "Bag End Porter"
            } else {
                "Woodland Changeling"
            };
            let other = put(&mut g, if enabled { P } else { Q }, body, Zone::Battlefield);
            let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let (p, t) = stats(&g, id);
            attack(&mut g, id);
            triggered(
                &mut g,
                (name == "Aurora Champion" && enabled)
                    .then_some(Target::Card(foe))
                    .as_slice(),
            );
            match name {
                "Aurora Champion" => assert_eq!(g.object_view(foe).tapped, enabled),
                "Bull-Rush Bruiser" | "Sabertooth Outrider" => {
                    assert_eq!(g.keywords(id).contains(Keywords::FIRST_STRIKE), enabled)
                }
                "Stampeding Elk Herd" => {
                    assert_eq!(g.keywords(id).contains(Keywords::TRAMPLE), enabled);
                    assert_eq!(g.keywords(other).contains(Keywords::TRAMPLE), enabled);
                }
                _ => assert_eq!(stats(&g, id), if enabled { (p + 1, t + 1) } else { (p, t) }),
            }
        }
    }
}

#[test]
fn attack_bonus_samples_the_battlefield() {
    for (name, expected) in [
        ("Bag End Porter", (5, 5)),
        ("Rampaging Classmate", (4, 2)),
        ("Timbermaw Larva", (4, 4)),
        ("Vile Deacon", (6, 6)),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let other = put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
        put(&mut g, Q, "Woodland Changeling", Zone::Battlefield);
        put(&mut g, P, "Boomerang, Blade Flinger", Zone::Battlefield);
        if name == "Vile Deacon" {
            put(&mut g, Q, "Firdoch Core", Zone::Battlefield);
        }
        for owner in [P, P, Q] {
            put(&mut g, owner, "Forest", Zone::Battlefield);
        }
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::Attack { card });
        act(&mut g, Action::Attack { card: other });
        act(&mut g, Action::FinishAttackers);
        resolve(&mut g);
        assert_eq!(stats(&g, card), expected, "{name}");
    }
}

#[test]
fn slimy_piper_counts_the_team_on_resolution() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Slimy Piper", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
    }
    let fourth = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    attack(&mut g, id);
    let mut smaller = g.clone();
    smaller.move_object(fourth, Zone::Hand);
    resolve(&mut smaller);
    assert_eq!(stats(&smaller, id), (3, 2));
    assert!(!smaller.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    resolve(&mut g);
    assert_eq!(stats(&g, id), (4, 3));
    assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn land_tap_state_matters_for_entry_or_attack() {
    for tapped in [false, true] {
        let mut g = scenario(P);
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        g.state.objects[land as usize].tapped = tapped;
        let attacker = put(&mut g, P, "Keldon Berserker", Zone::Battlefield);
        let card = put(&mut g, P, "Martyr's Soul", Zone::Hand);
        let convoker = put(&mut g, P, "Savannah Lions", Zone::Battlefield);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::BeginConvoke);
        let object = g.object_ref(convoker);
        act(
            &mut g,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::White,
            },
        );
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        resolve(&mut g);
        assert_eq!(stats(&g, card), if tapped { (3, 2) } else { (5, 4) });
        attack(&mut g, attacker);
        resolve(&mut g);
        assert_eq!(stats(&g, attacker), if tapped { (5, 3) } else { (2, 3) });
    }
}

#[test]
fn chronicler_checks_counters_on_resolution() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    play(&mut g, "Chronicler of Heroes");
    pass_pair(&mut g);
    assert!(!g.state.stack.is_empty());
    let mut empty = g.clone();
    resolve(&mut empty);
    assert_eq!(empty.state.players[P.index()].cards_drawn_this_turn, 0);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    resolve(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn cleric_counts_its_own_name_only_on_our_side() {
    let mut g = scenario(P);
    let name = "Cleric of the Forward Order";
    for p in [P, Q] {
        put(&mut g, p, name, Zone::Battlefield);
    }
    put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
    play(&mut g, name);
    resolve(&mut g);
    assert_eq!(g.state.players[P.index()].life, 24);
}

#[test]
fn festering_newt_weakens_an_opposing_creature() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Festering Newt", Zone::Battlefield);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.move_object(id, Zone::Graveyard);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    resolve(&mut g);
    assert_eq!(stats(&g, theirs), (1, 1));
}

#[test]
fn vampire_lacerator_checks_opponent_life_on_resolution() {
    let mut g = scenario(P);
    put(&mut g, P, "Vampire Lacerator", Zone::Battlefield);
    start_step(&mut g, Step::Upkeep);
    for life in [10, 11] {
        let mut copy = g.clone();
        copy.state.players[Q.index()].life = life;
        resolve(&mut copy);
        assert_eq!(
            copy.state.players[P.index()].life,
            if life == 10 { 20 } else { 19 }
        );
    }
}

#[test]
fn scouting_hawk_searches_for_a_basic_plains() {
    for ahead in [false, true] {
        let mut g = scenario(P);
        if ahead {
            put(&mut g, Q, "Forest", Zone::Battlefield);
        }
        let card = put(&mut g, P, "Plains", Zone::Library);
        let wrong = put(&mut g, P, "Island", Zone::Library);
        play(&mut g, "Scouting Hawk");
        if ahead {
            pass_pair(&mut g);
            pass_pair(&mut g);
            reject(&mut g, Action::ChooseSearch { card: wrong });
            act(&mut g, Action::ChooseSearch { card });
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
        }
        resolve(&mut g);
        assert_eq!(g.on_battlefield(card), ahead);
        if ahead {
            assert!(g.object_view(card).tapped);
        }
    }
}

#[test]
fn igneous_elemental_gets_a_discount_from_a_land_card() {
    for reduced in [false, true] {
        let mut g = scenario(P);
        put(
            &mut g,
            if reduced { P } else { Q },
            "Forest",
            Zone::Graveyard,
        );
        let id = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
        g.state.players[P.index()].mana = [0, 0, 0, 2, 0, 4];
        play(&mut g, "Igneous Elemental");
        triggered(&mut g, &[Target::Card(id)]);
        assert_eq!(g.object_view(id).damage, 2);
        assert_eq!(
            g.state.players[P.index()].mana[5],
            if reduced { 2 } else { 0 }
        );
    }
}

#[test]
fn gouged_zealot_counts_only_our_card_types() {
    for active in [false, true] {
        let mut g = scenario(P);
        let id = put(&mut g, P, "Gouged Zealot", Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        for name in ["Island", "Shock", "Bear Cub"] {
            put(&mut g, P, name, Zone::Graveyard);
        }
        put(
            &mut g,
            if active { P } else { Q },
            "Manakin",
            Zone::Graveyard,
        );
        attack(&mut g, id);
        resolve(&mut g);
        assert_eq!(g.object_view(id).damage, 0);
        assert_eq!(g.object_view(foe).damage, if active { 1 } else { 0 });
    }
}

#[test]
fn faithful_pikemaster_has_first_strike_only_on_our_turn() {
    let mut g = scenario(P);
    let card = play(&mut g, "Faithful Pikemaster");
    pass_pair(&mut g);
    pass_pair(&mut g);
    for _ in 0..2 {
        choose(&mut g, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Bottom,
                    ..
                }
            )
        });
    }
    resolve(&mut g);
    assert!(g.keywords(card).contains(Keywords::FIRST_STRIKE));
    g.state.active = Q;
    assert!(!g.keywords(card).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn amass_grows_a_single_army() {
    let mut g = scenario(P);
    play(&mut g, "Dunland Crebain");
    resolve(&mut g);
    let token = Card::from_catalogue_id(15270);
    let army = tokens(&g, P, token);
    assert_eq!(army.len(), 1);
    assert_eq!(stats(&g, army[0]), (2, 2));
    let vanguard = put(&mut g, P, "Easterling Vanguard", Zone::Battlefield);
    g.move_object(vanguard, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(tokens(&g, P, token), army);
    assert_eq!(stats(&g, army[0]), (3, 3));
}
