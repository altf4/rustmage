//! One-turn prevention from activated abilities, including repeated damage events.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;
const FREE: Mana = [0; 6];
const W: Mana = [1, 0, 0, 0, 0, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];
const ONE_W: Mana = [1, 0, 0, 0, 0, 1];

fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn enemy(g: &mut Game, name: &str) -> CardId {
    put(g, Q, name, Zone::Battlefield)
}
fn commit(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn shield(g: &mut Game, id: CardId, slot: u16, mana: Mana, target: Target) {
    exact_cost(g, mana, activate(id, slot));
    choose_targets(g, &[target]);
    commit(g);
    settle(g);
}
fn material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn shock(g: &mut Game, target: Target) {
    let spell = put(g, P, "Shock", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    cast(g, spell, Some(target));
    settle(g);
}
fn ping(g: &mut Game, target: Target) {
    let pyromancer = ally(g, "Prodigal Pyromancer");
    act(g, activate(pyromancer, 0));
    choose_targets(g, &[target]);
    pay(g);
    settle(g);
}

#[test]
fn healers_prevent_the_printed_amount_across_separate_hits() {
    for (name, mana, amount, printed) in [
        ("Alabaster Wall", FREE, 1, Keywords::DEFENDER),
        ("Aven Redeemer", FREE, 2, Keywords::FLYING),
        ("Benevolent Ancestor", FREE, 1, Keywords::DEFENDER),
        ("Clergy en-Vec", FREE, 1, Keywords::NONE),
        ("Combat Medic", ONE_W, 1, Keywords::NONE),
        ("Femeref Healer", FREE, 1, Keywords::NONE),
        ("Kithkin Healer", FREE, 1, Keywords::NONE),
        ("Loxodon Anchorite", FREE, 2, Keywords::NONE),
        ("Militant Monk", FREE, 1, Keywords::VIGILANCE),
        ("Samite Healer", FREE, 1, Keywords::NONE),
        ("Sanctum Custodian", FREE, 2, Keywords::NONE),
        ("Split-Tail Miko", W, 2, Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        assert_eq!(g.keywords(id), printed);
        shield(&mut g, id, 0, mana, Target::Player(Q));
        assert_eq!(g.object_view(id).tapped, name != "Combat Medic");
        let mut expired = g.clone();
        expired.begin_step(Step::Cleanup);
        expired.finish_cleanup();
        expired.state.active = P;
        crate::flows::start_step(&mut expired, Step::Main1);
        shock(&mut expired, Target::Player(Q));
        assert_eq!(expired.state.players[1].life, 18);
        shock(&mut g, Target::Player(P));
        assert_eq!(g.state.players[0].life, 18);
        ping(&mut g, Target::Player(Q));
        assert_eq!(g.state.players[1].life, 20, "{name}");
        shock(&mut g, Target::Player(Q));
        assert_eq!(g.state.players[1].life, 17 + amount, "{name}");
    }
}
#[test]
fn sacrificed_material_and_recurrence_use_their_original_zones() {
    for (name, slot, material_name, amount) in [
        ("Aurora Eidolon", 0, None, 3),
        ("Caregiver", 0, Some("Bear Cub"), 1),
        ("Goblin Legionnaire", 1, None, 2),
        ("Troubled Healer", 0, Some("Forest"), 2),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        if name == "Goblin Legionnaire" {
            let mut damage = g.clone();
            shield(&mut damage, id, 0, [0, 0, 0, 1, 0, 0], Target::Player(Q));
            assert_eq!(damage.state.players[1].life, 18);
            assert_eq!(damage.object_view(id).zone, Zone::Graveyard);
        }
        let chosen = material_name.map(|s| ally(&mut g, s));
        exact_cost(
            &mut g,
            if name == "Troubled Healer" { FREE } else { W },
            activate(id, slot),
        );
        choose_targets(&mut g, &[Target::Player(P)]);
        if let Some(chosen) = chosen {
            material(&mut g, chosen);
        }
        commit(&mut g);
        assert_eq!(g.object_view(chosen.unwrap_or(id)).zone, Zone::Graveyard);
        settle(&mut g);
        shock(&mut g, Target::Player(P));
        shock(&mut g, Target::Player(P));
        assert_eq!(g.state.players[0].life, 16 + amount);
        if name == "Aurora Eidolon" {
            let spell = put(&mut g, P, "Selesnya Evangel", Zone::Hand);
            g.state.players[0].mana = [1, 0, 0, 0, 1, 0];
            cast(&mut g, spell, None);
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            apply_raw_and_index(&mut g, Action::ChooseOptional { accept: true });
            settle(&mut g);
            assert_eq!(g.object_view(id).zone, Zone::Hand);
        }
    }
}
#[test]
fn extra_abilities_remain_independent_of_damage_shields() {
    for (name, slot, mana) in [
        ("D'Avenant Healer", 1, FREE),
        ("Necra Disciple", 1, W),
        ("Raka Disciple", 0, W),
        ("Serra Paladin", 0, FREE),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let other = ally(&mut g, "Bear Cub");
        let mut separate = g.clone();
        shield(&mut g, id, slot, mana, Target::Card(other));
        shock(&mut g, Target::Card(other));
        assert_eq!(g.object_view(other).damage, 1);
        assert!(g.object_view(id).tapped);
        match name {
            "D'Avenant Healer" => {
                reject(&mut separate, activate(id, 0));
                attack(&mut separate, other);
                shield(&mut separate, id, 0, FREE, Target::Card(other));
                assert_eq!(separate.object_view(other).damage, 1);
            }
            "Necra Disciple" => {
                for i in 0..5 {
                    let mut child = separate.clone();
                    let mut production = FREE;
                    production[i] = 1;
                    child.state.players[0].mana = G;
                    apply_raw_and_index(
                        &mut child,
                        Action::ActivateMana {
                            card: id,
                            ability: 0,
                            production,
                            payment: G,
                            counter_payment: Counters::default(),
                        },
                    );
                    assert_eq!(child.state.players[0].mana, production);
                    assert!(child.object_view(id).tapped);
                }
            }
            _ => {
                let flying = name == "Raka Disciple";
                shield(
                    &mut separate,
                    id,
                    1,
                    if flying { U } else { [2, 0, 0, 0, 0, 1] },
                    Target::Card(other),
                );
                assert_eq!(
                    separate.keywords(other),
                    if flying {
                        Keywords::FLYING
                    } else {
                        Keywords::VIGILANCE
                    }
                );
            }
        }
    }
}
#[test]
fn the_medic_counts_all_clerics_and_field_surgeon_taps_a_creature() {
    let mut g = scenario(P);
    let card = ally(&mut g, "Battlefield Medic");
    let giant = enemy(&mut g, "Ancient Brontodon");
    ally(&mut g, "Soldevi Adnate");
    enemy(&mut g, "Moonglove Changeling");
    shield(&mut g, card, 0, FREE, Target::Card(giant));
    shock(&mut g, Target::Card(giant));
    shock(&mut g, Target::Card(giant));
    assert_eq!(g.object_view(giant).damage, 1);

    let surgeon = ally(&mut g, "Field Surgeon");
    let helper = ally(&mut g, "Bear Cub");
    act(&mut g, activate(surgeon, 0));
    choose_targets(&mut g, &[Target::Card(giant)]);
    let object = g.object_ref(giant);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    material(&mut g, helper);
    commit(&mut g);
    settle(&mut g);
    assert!(g.object_view(helper).tapped);
    assert!(!g.object_view(surgeon).tapped);
    shock(&mut g, Target::Card(giant));
    assert_eq!(g.object_view(giant).damage, 2);
}

#[test]
fn limited_shields_require_an_artifact_creature_or_a_player() {
    let mut g = scenario(P);
    let blacksmith = ally(&mut g, "Argivian Blacksmith");
    let bow = enemy(&mut g, "Short Bow");
    let golem = enemy(&mut g, "Meteor Golem");
    act(&mut g, activate(blacksmith, 0));
    for bad in [bow, blacksmith] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bad),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(golem)]);
    pay(&mut g);
    settle(&mut g);
    shock(&mut g, Target::Card(golem));
    assert_eq!(g.object_view(golem).damage, 0);

    let vestige = ally(&mut g, "Noble Vestige");
    assert_eq!(g.keywords(vestige), Keywords::FLYING);
    act(&mut g, activate(vestige, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(golem),
        },
    );
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    settle(&mut g);
    shock(&mut g, Target::Player(Q));
    assert_eq!(g.state.players[1].life, 19);
}

#[test]
fn threshold_and_non_targeting_shields_apply_distinct_limits() {
    for (slot, amount) in [(0, 2), (1, 4)] {
        let mut g = scenario(P);
        let card = ally(&mut g, "Hallowed Healer");
        for _ in 0..6 {
            put(&mut g, P, "Forest", Zone::Graveyard);
        }
        reject(&mut g, activate(card, 1));
        if slot == 1 {
            put(&mut g, P, "Forest", Zone::Graveyard);
        }
        shield(&mut g, card, slot, FREE, Target::Player(Q));
        for _ in 0..3 {
            shock(&mut g, Target::Player(Q));
        }
        assert_eq!(g.state.players[1].life, 14 + amount);
    }
    for (name, mana) in [
        ("Ordruun Commando", W),
        ("Revered Elder", [0, 0, 0, 0, 0, 1]),
        ("Reinforced Bulwark", FREE),
    ] {
        let mut g = scenario(P);
        let card = ally(&mut g, name);
        exact_cost(&mut g, mana, activate(card, 0));
        commit(&mut g);
        settle(&mut g);
        if name == "Reinforced Bulwark" {
            assert_eq!(g.keywords(card), Keywords::DEFENDER);
            assert!(g.object_view(card).tapped);
            shock(&mut g, Target::Player(P));
            assert_eq!(g.state.players[0].life, 19);
        } else {
            ping(&mut g, Target::Card(card));
            assert_eq!(g.object_view(card).damage, 0);
            assert!(g.on_battlefield(card));
            shock(&mut g, Target::Card(card));
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn unlimited_shields_check_legendary_power_tap_and_subtype() {
    for (name, slot, recipient) in [
        ("Godtoucher", 0, "Ancient Brontodon"),
        ("Kitsune Healer", 1, "Yargle, Glutton of Urborg"),
        ("Wellgabber Apothecary", 0, "Merrow Levitator"),
        ("Wellgabber Apothecary", 0, "Kithkin Healer"),
    ] {
        let mut g = scenario(P);
        let card = ally(&mut g, name);
        let victim = enemy(&mut g, recipient);
        let bear = enemy(&mut g, "Bear Cub");
        if name == "Kitsune Healer" {
            let mut capped = g.clone();
            shield(&mut capped, card, 0, FREE, Target::Player(P));
            shock(&mut capped, Target::Player(P));
            assert_eq!(capped.state.players[0].life, 19);
        }
        if name == "Wellgabber Apothecary" {
            reject(&mut g, activate(card, slot));
            g.state.objects[victim as usize].tapped = true;
            g.state.objects[bear as usize].tapped = true;
        }
        exact_cost(
            &mut g,
            if slot == 1 { FREE } else { ONE_W },
            activate(card, slot),
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bear),
            },
        );
        choose_targets(&mut g, &[Target::Card(victim)]);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(card).tapped, name != "Wellgabber Apothecary");
        for _ in 0..3 {
            shock(&mut g, Target::Card(victim));
        }
        assert!(g.on_battlefield(victim));
        assert_eq!(g.object_view(victim).damage, 0);
    }
}
#[test]
fn only_combat_damage_is_prevented_in_both_directions() {
    for (name, mana, printed) in [
        ("Elvish Scout", G, Keywords::NONE),
        ("Moonlight Geist", [1, 0, 0, 0, 0, 3], Keywords::FLYING),
        ("Urborg Phantom", U, Keywords::CANT_BLOCK),
    ] {
        let mut g = scenario(P);
        let card = ally(&mut g, name);
        assert_eq!(g.keywords(card), printed);
        let scout = name == "Elvish Scout";
        let attacker = if scout {
            reject(&mut g, activate(card, 0));
            ally(&mut g, "Bear Cub")
        } else {
            card
        };
        let blocker = enemy(&mut g, "Air Elemental");
        attack(&mut g, attacker);
        exact_cost(&mut g, mana, activate(card, 0));
        if scout {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
            choose_targets(&mut g, &[Target::Card(attacker)]);
        }
        commit(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(attacker).tapped, !scout);
        let mut spell = g.clone();
        shock(&mut spell, Target::Card(attacker));
        assert_eq!(spell.object_view(attacker).zone, Zone::Graveyard);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| {
            g.state.step == Step::EndCombat && g.state.pending == Pending::Priority
        });
        for id in [attacker, blocker] {
            assert!(g.on_battlefield(id));
            assert_eq!(g.object_view(id).damage, 0);
        }
    }
}
#[test]
fn the_opponent_can_draw_separately_from_the_creature_shield() {
    let mut g = scenario(P);
    let card = ally(&mut g, "Soldevi Heretic");
    let creature = ally(&mut g, "Bear Cub");
    exact_cost(&mut g, W, activate(card, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(Q));
    for accept in [false, true] {
        let mut branch = g.clone();
        apply_raw_and_index(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        assert_eq!(
            branch.state.players[1].cards_drawn_this_turn,
            u64::from(accept)
        );
        shock(&mut branch, Target::Card(creature));
        assert!(branch.on_battlefield(creature));
        assert_eq!(branch.object_view(creature).damage, 0);
        shock(&mut branch, Target::Player(Q));
        assert_eq!(branch.state.players[1].life, 18);
    }
}

#[test]
fn a_sacrificed_fighter_stops_damage_from_only_the_chosen_combatant() {
    let mut g = scenario(P);
    let card = ally(&mut g, "Resistance Fighter");
    let attacker = ally(&mut g, "Bear Cub");
    let blocker = enemy(&mut g, "Bear Cub");
    attack(&mut g, attacker);
    shield(&mut g, card, 0, FREE, Target::Card(blocker));
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| {
        g.state.step == Step::EndCombat && g.state.pending == Pending::Priority
    });
    assert!(g.on_battlefield(attacker));
    assert_eq!(g.object_view(attacker).damage, 0);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
}
