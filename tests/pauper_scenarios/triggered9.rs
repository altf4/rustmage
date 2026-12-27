//! Trigger timing, linked exile, hybrid spell colors, and cost choices.
use crate::flows::{advance, attack, resolve, start_step, tokens};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn mimics_need_both_colors_and_accept_either_hybrid_payment() {
    for (name, a, b, mono, expected, ability) in [
        (
            "Battlegate Mimic",
            3,
            0,
            "Gray Ogre",
            (4, 2),
            Keywords::FIRST_STRIKE,
        ),
        (
            "Nightsky Mimic",
            0,
            2,
            "Savannah Lions",
            (4, 4),
            Keywords::FLYING,
        ),
        (
            "Riverfall Mimic",
            1,
            3,
            "Gray Ogre",
            (3, 3),
            Keywords::CANT_BE_BLOCKED,
        ),
        (
            "Shorecrasher Mimic",
            4,
            1,
            "Bear Cub",
            (5, 3),
            Keywords::TRAMPLE,
        ),
        (
            "Woodlurker Mimic",
            2,
            4,
            "Bear Cub",
            (4, 5),
            Keywords::WITHER,
        ),
    ] {
        for color in [a, b] {
            let mut g = scenario(P);
            let id = put(&mut g, P, name, Zone::Battlefield);
            play(&mut g, mono);
            resolve(&mut g);
            assert_eq!(stats(&g, id), (2, 1));
            let mut mana = [0, 0, 0, 0, 0, 1];
            mana[color] = 1;
            g.state.players[P.index()].mana = mana;
            let another = play(&mut g, name);
            resolve(&mut g);
            assert_eq!(stats(&g, id), expected, "{name}");
            assert!(g.keywords(id).contains(ability));
            assert_eq!(stats(&g, another), (2, 1));
        }
    }
}

#[test]
fn a_delayed_draw_at_the_next_upkeep() {
    for name in ["Carrier Pigeons", "Pyknite"] {
        let mut g = scenario(P);
        let id = play(&mut g, name);
        resolve(&mut g);
        g.move_object(id, Zone::Graveyard);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == Q && g.state.step == Step::Upkeep
        });
        resolve(&mut g);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            1,
            "{name}"
        );
        assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn attacking_schedules_a_change_at_end_of_combat() {
    for (name, zone) in [
        ("Ceremonial Guard", Zone::Graveyard),
        ("Phantom Whelp", Zone::Hand),
        ("Saprazzan Outrigger", Zone::Library),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert!(g.on_battlefield(id));
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        resolve(&mut g);
        assert_eq!(g.object_view(id).zone, zone, "{name}");
        if zone == Zone::Library {
            assert_eq!(g.state.players[P.index()].library.last(), Some(&id));
        }
    }
}

#[test]
fn blocking_and_becoming_blocked_each_trigger_once() {
    for (name, after) in [
        ("Chub Toad", (3, 3)),
        ("Dromosaur", (4, 1)),
        ("Goblin Elite Infantry", (1, 1)),
        ("Raging Gorilla", (4, 1)),
    ] {
        for side in [P, Q] {
            let mut g = scenario(P);
            let attacker = put(
                &mut g,
                P,
                if side == P { name } else { "Bear Cub" },
                Zone::Battlefield,
            );
            let blocker = put(
                &mut g,
                Q,
                if side == Q { name } else { "Bear Cub" },
                Zone::Battlefield,
            );
            let extra = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            let id = if side == P { attacker } else { blocker };
            let before = stats(&g, id);
            attack(&mut g, attacker);
            resolve(&mut g);
            assert_eq!(stats(&g, id), before);
            advance(&mut g, |g| g.state.pending == Pending::Blockers);
            act(&mut g, Action::Block { attacker, blocker });
            if side == P {
                act(
                    &mut g,
                    Action::Block {
                        attacker,
                        blocker: extra,
                    },
                );
            }
            act(&mut g, Action::FinishBlockers);
            resolve(&mut g);
            assert_eq!(stats(&g, id), after, "{name}");
        }
    }
}

#[test]
fn vanguard_counts_another_elf_on_either_side() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let id = put(&mut g, P, "Elvish Vanguard", Zone::Battlefield);
        let other = put(&mut g, p, "Bear Cub", Zone::Hand);
        cast(&mut g, other, None);
        resolve(&mut g);
        assert_eq!(stats(&g, id), (1, 1));
        let elf = put(&mut g, p, "Woodland Changeling", Zone::Hand);
        cast(&mut g, elf, None);
        resolve(&mut g);
        assert_eq!(stats(&g, id), (2, 2));
    }
}

#[test]
fn foe_liage_counts_any_land_on_its_controllers_turn() {
    let mut g = scenario(P);
    let active = put(&mut g, P, "Foe-liage", Zone::Battlefield);
    let inactive = put(&mut g, Q, "Foe-liage", Zone::Battlefield);
    let card = put(&mut g, P, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card });
    resolve(&mut g);
    assert_eq!(stats(&g, active), (4, 4));
    assert_eq!(stats(&g, inactive), (3, 3));
}

#[test]
fn linked_exile_and_departure_are_separate_triggers() {
    for (name, object) in [("Faceless Butcher", "Bear Cub"), ("Petravark", "Forest")] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, object, Zone::Battlefield);
        let id = play(&mut g, name);
        pass_pair(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let mut departed = g.clone();
        departed.move_object(id, Zone::Hand);
        resolve(&mut departed);
        assert_eq!(departed.object_view(target).zone, Zone::Exile, "{name}");
        resolve(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile, "{name}");
        g.move_object(id, Zone::Hand);
        resolve(&mut g);
        assert!(g.on_battlefield(target));
        assert_eq!(g.object_view(target).controller, Q);
    }
}

#[test]
fn gravegouger_links_cards_in_one_graveyard() {
    let mut g = scenario(P);
    let first = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let second = put(&mut g, Q, "Island", Zone::Graveyard);
    let other = put(&mut g, P, "Forest", Zone::Graveyard);
    let source = play(&mut g, "Gravegouger");
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    resolve(&mut g);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    g.move_object(source, Zone::Graveyard);
    resolve(&mut g);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn hunting_drake_accepts_red_or_green_creatures() {
    for name in ["Gray Ogre", "Bear Cub"] {
        let mut g = scenario(P);
        let valid = put(&mut g, Q, name, Zone::Battlefield);
        let invalid = put(&mut g, Q, "Savannah Lions", Zone::Battlefield);
        play(&mut g, "Hunting Drake");
        pass_pair(&mut g);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
        triggered(&mut g, &[Target::Card(valid)]);
        assert_eq!(g.state.players[Q.index()].library.last(), Some(&valid));
    }
}

#[test]
fn outfitter_attaches_our_equipment_to_our_creature() {
    let mut g = scenario(P);
    let equipment = put(&mut g, P, "Swiftfoot Boots", Zone::Battlefield);
    let rival = put(&mut g, Q, "Swiftfoot Boots", Zone::Battlefield);
    let id = play(&mut g, "Kor Outfitter");
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    triggered(&mut g, &[Target::Card(equipment), Target::Card(id)]);
    assert_eq!(g.object_view(equipment).attached_to, Some(g.object_ref(id)));
    assert!(g.keywords(id).contains(Keywords::HASTE));
}

#[test]
fn mana_skimmer_only_taps_a_land_of_the_damaged_player() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Mana Skimmer", Zone::Battlefield);
    let ours = put(&mut g, P, "Island", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Forest", Zone::Battlefield);
    attack(&mut g, id);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    triggered(&mut g, &[Target::Card(theirs)]);
    assert!(g.object_view(theirs).tapped);
    g.state.active = Q;
    assert!(!g.untap_active_player());
    assert!(g.object_view(theirs).tapped);
    assert!(!g.untap_active_player());
    assert!(!g.object_view(theirs).tapped);
}

#[test]
fn poison_tracks_the_damaged_player() {
    for (name, n) in [("Marsh Viper", 2), ("Pit Scorpion", 1)] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        resolve(&mut g);
        assert_eq!(g.state.players[Q.index()].poison_counters, n, "{name}");
        assert_eq!(g.state.players[P.index()].poison_counters, 0);
    }
}

#[test]
fn manticore_uses_separate_counter_and_damage_targets() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let id = play(&mut g, "Manticore of the Gauntlet");
    triggered(&mut g, &[Target::Card(bear), Target::Player(Q)]);
    assert_eq!(stats(&g, id), (5, 4));
    assert_eq!(stats(&g, bear), (1, 1));
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn medicine_runner_can_leave_or_remove_a_single_counter() {
    for remove in [false, true] {
        let mut g = scenario(P);
        let artifact = put(&mut g, Q, "Manakin", Zone::Battlefield);
        g.add_counter(artifact, CounterKind::Charge, 2);
        play(&mut g, "Medicine Runner");
        pass_pair(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(artifact),
            },
        );
        pass_pair(&mut g);
        if remove {
            act(
                &mut g,
                Action::SelectTargetCounter {
                    counter: CounterKind::Charge,
                },
            );
        }
        if g.legal_actions()
            .contains(&Action::FinishTargetCounterRemoval)
        {
            act(&mut g, Action::FinishTargetCounterRemoval);
        }
        resolve(&mut g);
        assert_eq!(
            g.counter_count(artifact, CounterKind::Charge),
            if remove { 1 } else { 2 }
        );
    }
}

#[test]
fn nivix_cyclops_can_attack_after_a_spell() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Nivix Cyclops", Zone::Battlefield);
    let mut idle = g.clone();
    advance(&mut idle, |g| g.state.pending == Pending::Attackers);
    reject(&mut idle, Action::Attack { card });
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    resolve(&mut g);
    assert_eq!(stats(&g, card), (4, 4));
    assert!(g.keywords(card).contains(Keywords::DEFENDER));
    attack(&mut g, card);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 14);
}

#[test]
fn pith_driller_can_pay_life_instead_of_black_mana() {
    for (payment, spent) in [([0, 0, 1, 0, 0, 4], 0), ([0, 0, 0, 0, 0, 4], 2)] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Pith Driller", Zone::Hand);
        let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.players[P.index()].mana = payment;
        act(&mut g, Action::AnnounceCast { card });
        let cost = g
            .observe(P)
            .cost_choices
            .into_iter()
            .find(|route| route.phyrexian_life.unwrap_or(0) == spent)
            .unwrap()
            .index;
        act(&mut g, Action::ChooseSpellCost { cost });
        if spent > 0 {
            act(&mut g, Action::BeginOrderedCosts);
            for kind in [CastCostClause::Life(spent), CastCostClause::Mana] {
                let costs = g.observe(P).cast_costs.unwrap();
                let clause = costs
                    .clauses
                    .iter()
                    .position(|c| c.clause == kind && !c.paid)
                    .unwrap() as u16;
                act(&mut g, Action::ChooseCastCost { clause });
            }
        }
        act(&mut g, Action::PayCosts { payment });
        triggered(&mut g, &[Target::Card(target)]);
        assert_eq!(g.state.players[P.index()].life, 20 - i128::from(spent));
        assert_eq!(g.object_view(target).counters.minus_one, 1);
    }
}

#[test]
fn rummage_requires_discarding_a_card() {
    for name in ["Plundering Predator", "Wandering Champion"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Mountain", Zone::Hand);
        if name == "Wandering Champion" {
            put(&mut g, P, "Shimmerscale Drake", Zone::Battlefield);
            let id = put(&mut g, P, name, Zone::Battlefield);
            attack(&mut g, id);
            advance(&mut g, |g| g.state.step == Step::CombatDamage);
        } else {
            play(&mut g, name);
            pass_pair(&mut g);
        }
        pass_pair(&mut g);
        let mut skip = g.clone();
        act(&mut skip, Action::DeclineEffectPayment);
        resolve(&mut skip);
        assert_eq!(skip.state.players[P.index()].cards_drawn_this_turn, 0);
        act(&mut g, Action::Discard { card });
        if g.legal_actions().contains(&Action::FinishEffectChoice) {
            act(&mut g, Action::FinishEffectChoice);
        }
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn putrid_warrior_chooses_a_life_change_for_both_players() {
    for mode in [0, 1] {
        let mut g = scenario(P);
        let id = put(&mut g, P, "Putrid Warrior", Zone::Battlefield);
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        act(&mut g, Action::ChooseMode { mode });
        resolve(&mut g);
        let delta = if mode == 0 { -1 } else { 1 };
        assert_eq!(g.state.players[P.index()].life, 20 + delta);
        assert_eq!(g.state.players[Q.index()].life, 18 + delta);
    }
}

#[test]
fn saltskitter_flickers_for_another_creature() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let id = put(&mut g, P, "Saltskitter", Zone::Battlefield);
        let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
        cast(&mut g, bear, None);
        resolve(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        start_step(&mut g, Step::End);
        resolve(&mut g);
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).controller, P);
    }
}

#[test]
fn silt_crawler_taps_all_our_lands() {
    let mut g = scenario(P);
    let ours = [
        put(&mut g, P, "Forest", Zone::Battlefield),
        put(&mut g, P, "Plains", Zone::Battlefield),
    ];
    let theirs = put(&mut g, Q, "Forest", Zone::Battlefield);
    let id = play(&mut g, "Silt Crawler");
    resolve(&mut g);
    for land in ours {
        assert!(g.object_view(land).tapped);
    }
    assert!(!g.object_view(id).tapped && !g.object_view(theirs).tapped);
}

#[test]
fn warbeast_amasses_for_itself_or_another_large_creature() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Warbeast of Gorgoroth", Zone::Battlefield);
    for (owner, name) in [(P, "Bear Cub"), (Q, "Bag End Porter")] {
        let wrong = put(&mut g, owner, name, Zone::Battlefield);
        g.move_object(wrong, Zone::Graveyard);
        resolve(&mut g);
        assert!(tokens(&g, P, Card::from_catalogue_id(15270)).is_empty());
    }
    let large = put(&mut g, P, "Bag End Porter", Zone::Battlefield);
    g.move_object(large, Zone::Graveyard);
    resolve(&mut g);
    let army = tokens(&g, P, Card::from_catalogue_id(15270));
    assert_eq!(army.len(), 1);
    assert_eq!(stats(&g, army[0]), (2, 2));
    g.move_object(id, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(stats(&g, army[0]), (4, 4));
}
