//! Token identities, delayed sacrifices, modal entry abilities and ninjutsu.
use crate::flows::{advance, announce_activation, attack, resolve, start_step, tokens};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn only_token(g: &Game, number: u16) -> CardId {
    let all = tokens(g, P, Card::from_catalogue_id(number));
    assert_eq!(all.len(), 1);
    all[0]
}

#[test]
fn entry_and_death_leave_the_expected_permanent() {
    for (name, recipe, death, expected, subtype) in [
        ("Brindle Shoat", 15988, true, (3, 3), "Boar"),
        ("Desperate Sentry", 15992, true, (3, 2), "Horror"),
        ("Enlightened Maniac", 15992, false, (3, 2), "Eldrazi"),
        ("Irregular Cohort", 15993, false, (2, 2), "Shapeshifter"),
        ("Myr Sire", 15996, true, (1, 1), "Myr"),
        ("Penumbra Bobcat", 15997, true, (2, 1), "Cat"),
        ("Penumbra Spider", 15998, true, (2, 4), "Spider"),
    ] {
        let mut g = scenario(P);
        let id = play(&mut g, name);
        resolve(&mut g);
        if name == "Desperate Sentry" {
            assert_eq!(stats(&g, id), (1, 2));
            for card in ["Shock", "Island", "Manakin"] {
                put(&mut g, P, card, Zone::Graveyard);
            }
            assert_eq!(stats(&g, id), (4, 2));
        }
        if death {
            assert!(tokens(&g, P, Card::from_catalogue_id(recipe)).is_empty());
            g.move_object(id, Zone::Graveyard);
            resolve(&mut g);
        }
        let token = only_token(&g, recipe);
        assert_eq!(stats(&g, token), expected, "{name}");
        assert!(g.has_subtype(token, subtype));
        if name == "Myr Sire" {
            assert!(g.has_subtype(token, "Phyrexian"));
        }
        if name == "Irregular Cohort" {
            assert!(g.has_subtype(id, "Wizard") && g.has_subtype(token, "Angel"));
        }
        if name == "Penumbra Spider" {
            assert!(g.keywords(token).contains(Keywords::REACH));
        }
    }
}

#[test]
fn foul_watcher_can_surveil_a_fourth_type() {
    let mut g = scenario(P);
    for name in ["Island", "Shock", "Bear Cub"] {
        put(&mut g, P, name, Zone::Graveyard);
    }
    let card = put(&mut g, P, "Manakin", Zone::Library);
    let id = play(&mut g, "Foul Watcher");
    pass_pair(&mut g);
    assert_eq!(stats(&g, id), (1, 2));
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Graveyard,
        },
    );
    resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(stats(&g, id), (2, 2));
    g.move_object(card, Zone::Exile);
    assert_eq!(stats(&g, id), (1, 2));
}

#[test]
fn swinemaster_can_add_a_tapped_attacker() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Carefree Swinemaster", Zone::Battlefield);
    attack(&mut g, id);
    let payment = [0, 0, 0, 0, 1, 1];
    g.state.players[P.index()].mana = payment;
    pass_pair(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::DeclineResolutionMana);
    resolve(&mut skip);
    assert!(tokens(&skip, P, Card::from_catalogue_id(15989)).is_empty());
    act(&mut g, Action::PayResolutionMana { payment });
    resolve(&mut g);
    let boar = only_token(&g, 15989);
    assert!(g.object_view(boar).tapped);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn scions_can_pay_for_mana_without_tapping() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Carrier Thrall", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    g.move_object(id, Zone::Graveyard);
    resolve(&mut g);
    let card = only_token(&g, 15990);
    assert_eq!(stats(&g, card), (1, 1));
    assert!(g.has_subtype(card, "Scion") && g.has_subtype(card, "Eldrazi"));
    act(
        &mut g,
        Action::ActivateMana {
            card,
            ability: 0,
            payment: [0; 6],
            production: [0, 0, 0, 0, 0, 1],
            counter_payment: Counters::default(),
        },
    );
    assert!(!g.on_battlefield(card));
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 0, 1]);
}

#[test]
fn squid_evades_only_defenders_with_an_island() {
    for island in [false, true] {
        let mut g = scenario(P);
        put(
            &mut g,
            if island { Q } else { P },
            "Island",
            Zone::Battlefield,
        );
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let wall = play(&mut g, "Coral Barrier");
        resolve(&mut g);
        assert!(g.keywords(wall).contains(Keywords::DEFENDER));
        let attacker = only_token(&g, 15991);
        assert_eq!(stats(&g, attacker), (1, 1));
        g.state.objects[attacker as usize].summoning_sick = false;
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        let action = Action::Block { attacker, blocker };
        if island {
            reject(&mut g, action);
        } else {
            act(&mut g, action);
        }
    }
}

#[test]
fn tapped_creature_raid_and_gate_checks_create_different_tokens() {
    for (name, recipe, size) in [
        ("Mardu Hordechief", 15994, 1),
        ("Sunspire Gatekeepers", 16001, 2),
        ("Supply Caravan", 16002, 1),
    ] {
        for enabled in [false, true] {
            let mut g = scenario(P);
            let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            if enabled {
                match name {
                    "Mardu Hordechief" => {
                        attack(&mut g, ally);
                        advance(&mut g, |g| g.state.step == Step::Main2);
                        g.state.players[P.index()].mana = [4; 6];
                    }
                    "Sunspire Gatekeepers" => {
                        for _ in 0..2 {
                            put(&mut g, P, "Azorius Guildgate", Zone::Battlefield);
                        }
                    }
                    _ => g.state.objects[ally as usize].tapped = true,
                }
            }
            play(&mut g, name);
            resolve(&mut g);
            if enabled {
                let id = only_token(&g, recipe);
                assert_eq!(stats(&g, id), (size, size));
                assert_eq!(
                    g.keywords(id).contains(Keywords::VIGILANCE),
                    name != "Mardu Hordechief"
                );
            } else {
                assert!(tokens(&g, P, Card::from_catalogue_id(recipe)).is_empty());
            }
        }
    }
}

#[test]
fn rukh_egg_waits_until_the_end_step() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Rukh Egg", Zone::Battlefield);
    g.move_object(card, Zone::Graveyard);
    resolve(&mut g);
    assert!(tokens(&g, P, Card::from_catalogue_id(15999)).is_empty());
    g.move_object(card, Zone::Exile);
    start_step(&mut g, Step::End);
    resolve(&mut g);
    let bird = only_token(&g, 15999);
    assert_eq!(stats(&g, bird), (4, 4));
    assert!(g.has_subtype(bird, "Bird") && g.keywords(bird).contains(Keywords::FLYING));
}

#[test]
fn schoolmaster_makes_a_wizard_on_tap() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Stonybrook Schoolmaster", Zone::Battlefield);
    attack(&mut g, source);
    triggered(&mut g, &[]);
    let id = only_token(&g, 16000);
    assert!(g.has_subtype(id, "Merfolk") && g.has_subtype(id, "Wizard"));
    assert!(!g.object_view(id).tapped);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 19);
}

#[test]
fn splicers_affect_other_golems_too() {
    for (name, count, grant) in [
        ("Maul Splicer", 2, Keywords::TRAMPLE),
        ("Sensor Splicer", 1, Keywords::VIGILANCE),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Woodland Changeling", Zone::Battlefield);
        let foe = put(&mut g, Q, "Woodland Changeling", Zone::Battlefield);
        let source = play(&mut g, name);
        resolve(&mut g);
        let golems = tokens(&g, P, Card::from_catalogue_id(6682));
        assert_eq!(golems.len(), count);
        for golem in golems {
            assert_eq!(stats(&g, golem), (3, 3));
            assert!(g.keywords(golem).contains(grant));
        }
        let core = put(&mut g, P, "Firdoch Core", Zone::Battlefield);
        assert!(g.has_subtype(core, "Golem"));
        assert!(!g.keywords(core).contains(grant), "{name}");
        assert!(g.keywords(ally).contains(grant));
        assert!(!g.keywords(foe).contains(grant));
        g.move_object(source, Zone::Hand);
        assert!(!g.keywords(ally).contains(grant));
    }
}

#[test]
fn duskshell_crawler_grants_trample_only_to_our_countered_creatures() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.add_counter(foe, CounterKind::PlusOne, 1);
    let id = play(&mut g, "Duskshell Crawler");
    triggered(&mut g, &[Target::Card(ally)]);
    assert_eq!(stats(&g, ally), (3, 3));
    assert!(g.keywords(ally).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(foe).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
}

#[test]
fn shambler_uses_last_known_power() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Nested Shambler", Zone::Battlefield);
    g.add_counter(source, CounterKind::PlusOne, 2);
    g.move_object(source, Zone::Graveyard);
    resolve(&mut g);
    let squirrels = tokens(&g, P, Card::from_catalogue_id(5304));
    assert_eq!(squirrels.len(), 3);
    for token in squirrels {
        assert!(g.object_view(token).tapped && g.has_subtype(token, "Squirrel"));
    }
}

#[test]
fn ninjutsu_changes_the_attacker_before_damage() {
    for (name, payment, power) in [
        ("Ninja of the Deep Hours", [0, 1, 0, 0, 0, 1], 2),
        ("Okiba-Gang Shinobi", [0, 0, 1, 0, 0, 3], 3),
        ("Azra Smokeshaper", [0, 0, 1, 0, 0, 1], 3),
        ("Mistblade Shinobi", [0, 1, 0, 0, 0, 0], 1),
        ("Moonblade Shinobi", [0, 1, 0, 0, 0, 2], 3),
        ("Skullsnatcher", [0, 0, 1, 0, 0, 0], 2),
    ] {
        let mut g = scenario(P);
        let ninja = put(&mut g, P, name, Zone::Hand);
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let hand = [
            put(&mut g, Q, "Plains", Zone::Hand),
            put(&mut g, Q, "Island", Zone::Hand),
        ];
        let grave = [
            put(&mut g, Q, "Shock", Zone::Graveyard),
            put(&mut g, Q, "Bear Cub", Zone::Graveyard),
        ];
        let announce = Action::AnnounceActivate {
            card: ninja,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut g, announce);
        attack(&mut g, ally);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::FinishBlockers);
        g.state.players[P.index()].mana = payment;
        announce_activation(&mut g, ninja, 0);
        let object = g.object_ref(ally);
        act(&mut g, Action::ChooseAdditionalCost { object });
        act(&mut g, Action::PayCosts { payment });
        assert_eq!(g.object_view(ally).zone, Zone::Hand);
        triggered(
            &mut g,
            (name == "Azra Smokeshaper")
                .then_some(Target::Card(ninja))
                .as_slice(),
        );
        assert!(g.on_battlefield(ninja) && g.object_view(ninja).tapped);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.state.players[Q.index()].life, 20 - power);
        let targets = match name {
            "Mistblade Shinobi" => vec![Target::Card(foe)],
            "Skullsnatcher" => vec![Target::Card(grave[0]), Target::Card(grave[1])],
            _ => vec![],
        };
        triggered(&mut g, &targets);
        match name {
            "Ninja of the Deep Hours" => {
                assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1)
            }
            "Okiba-Gang Shinobi" => {
                for id in hand {
                    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
                }
            }
            "Azra Smokeshaper" => assert!(g.keywords(ninja).contains(Keywords::INDESTRUCTIBLE)),
            "Mistblade Shinobi" => assert_eq!(g.object_view(foe).zone, Zone::Hand),
            "Moonblade Shinobi" => {
                let illusion = only_token(&g, 15995);
                assert!(
                    g.has_subtype(illusion, "Illusion")
                        && g.keywords(illusion).contains(Keywords::FLYING)
                );
            }
            _ => {
                for id in grave {
                    assert_eq!(g.object_view(id).zone, Zone::Exile);
                }
            }
        }
    }
}

#[test]
fn choose_the_counter_or_the_other_mode_on_entry() {
    for name in [
        "Ainok Guide",
        "Aven Surveyor",
        "Defiant Ogre",
        "Hooded Assassin",
        "Sandsteppe Outcast",
        "Saurian Symbiote",
        "Trusty Retriever",
    ] {
        for mode in [0, 1] {
            let mut g = scenario(P);
            let grave = put(&mut g, P, "Manakin", Zone::Graveyard);
            let land = put(&mut g, P, "Island", Zone::Library);
            put(&mut g, P, "Shock", Zone::Library);
            let artifact = put(&mut g, Q, "Manakin", Zone::Battlefield);
            let foe = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
            let spell = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(foe)));
            resolve(&mut g);
            let source = play(&mut g, name);
            pass_pair(&mut g);
            act(&mut g, Action::ChooseMode { mode });
            if mode == 0 {
                resolve(&mut g);
                assert_eq!(g.object_view(source).counters.plus_one, 1, "{name}");
                assert!(g.on_battlefield(foe) && g.on_battlefield(artifact));
                continue;
            }
            match name {
                "Ainok Guide" => {
                    pass_pair(&mut g);
                    act(&mut g, Action::ChooseSearch { card: land });
                    if g.legal_actions().contains(&Action::FinishSearch) {
                        act(&mut g, Action::FinishSearch);
                    }
                    resolve(&mut g);
                    assert_eq!(g.state.players[P.index()].library.last(), Some(&land));
                }
                "Aven Surveyor" | "Hooded Assassin" => {
                    triggered(&mut g, &[Target::Card(foe)]);
                    assert_eq!(
                        g.object_view(foe).zone,
                        if name == "Aven Surveyor" {
                            Zone::Hand
                        } else {
                            Zone::Graveyard
                        }
                    );
                }
                "Defiant Ogre" => {
                    triggered(&mut g, &[Target::Card(artifact)]);
                    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
                }
                "Trusty Retriever" => {
                    triggered(&mut g, &[Target::Card(grave)]);
                    assert_eq!(g.object_view(grave).zone, Zone::Hand);
                }
                _ => {
                    resolve(&mut g);
                    let token = only_token(
                        &g,
                        if name == "Sandsteppe Outcast" {
                            5342
                        } else {
                            6979
                        },
                    );
                    assert_eq!(stats(&g, token), (1, 1));
                }
            }
            assert_eq!(g.object_view(source).counters.plus_one, 0);
        }
    }
}

#[test]
fn optional_life_costs_can_be_declined() {
    for (name, price) in [
        ("Carnophage", 1),
        ("Sangrophage", 2),
        ("Zhentarim Bandit", 1),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Battlefield);
        let bandit = name == "Zhentarim Bandit";
        if bandit {
            attack(&mut g, source);
        } else {
            start_step(&mut g, Step::Upkeep);
        }
        pass_pair(&mut g);
        for accept in [false, true] {
            let mut copy = g.clone();
            act(
                &mut copy,
                if accept {
                    Action::PayResolutionLife
                } else {
                    Action::DeclineResolutionLife
                },
            );
            resolve(&mut copy);
            assert_eq!(
                copy.state.players[P.index()].life,
                if accept { 20 - price } else { 20 }
            );
            assert_eq!(copy.object_view(source).tapped, bandit || !accept);
            assert_eq!(
                tokens(&copy, P, crate::flows::TREASURE).len(),
                usize::from(accept && bandit)
            );
        }
    }
}

#[test]
fn brackwater_leaves_at_the_next_end_step() {
    for unearth in [false, true] {
        let mut g = scenario(P);
        let id = put(
            &mut g,
            P,
            "Brackwater Elemental",
            if unearth {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            },
        );
        if unearth {
            pay_activation(&mut g, id, 0, [0, 1, 0, 0, 0, 2], None);
            resolve(&mut g);
        }
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == Step::Main2);
        assert!(g.on_battlefield(id));
        if !unearth {
            // The attacking player still controls the delayed ability.
            let mut stolen = g.clone();
            stolen.change_controller(stolen.object_ref(id), Q);
            start_step(&mut stolen, Step::End);
            triggered(&mut stolen, &[]);
            assert!(stolen.on_battlefield(id));
            assert_eq!(stolen.object_view(id).controller, Q);
        }
        start_step(&mut g, Step::End);
        triggered(&mut g, &[]);
        assert_eq!(
            g.object_view(id).zone,
            if unearth {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn loyal_sentry_destroys_the_pair_before_damage() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Loyal Sentry", Zone::Battlefield);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    resolve(&mut g);
    for id in [attacker, blocker] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[P.index()].life, 20);
}
