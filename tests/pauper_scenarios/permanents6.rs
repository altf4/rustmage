//! Dynamic Pauper Auras and the distinction between the Aura's and bearer's triggers.
use super::bonus_spells::kicker;
use super::keywords::pay_activation;
use super::permanents::{activate, granted, play, resolve_on};
use crate::flows::{apply_raw_and_index, choose_targets, choose_when_ready};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn conclave_counts_all_other_creatures_including_convokers() {
    for controller in [P, Q] {
        let mut g = scenario(P);
        let unit = put(&mut g, controller, "Bear Cub", Zone::Battlefield);
        let helper = put(&mut g, P, "Squire", Zone::Battlefield);
        let card = put(&mut g, P, "Conclave's Blessing", Zone::Hand);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &[Target::Card(unit)]);
        act(&mut g, Action::BeginConvoke);
        let object = g.object_ref(helper);
        apply_raw_and_index(
            &mut g,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::White,
            },
        );
        pay(&mut g);
        settle(&mut g);
        assert!(g.object_view(helper).tapped);
        assert_eq!(stats(&g, unit), (2, 4));
        let extra = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&g, unit), (2, 6));
        g.move_object(helper, Zone::Exile);
        g.move_object(extra, Zone::Exile);
        assert_eq!(stats(&g, unit), (2, 2));
    }
}
#[test]
fn the_bearers_opponent_must_lose_a_creature_for_eternal_thirst() {
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Squire", Zone::Battlefield);
    let aura = play(&mut g, "Eternal Thirst", Some(Target::Card(unit)));
    assert!(g.keywords(unit).contains(Keywords::LIFELINK));
    resolve_on(&mut g, "Murder", enemy);
    assert_eq!(stats(&g, unit), (2, 2));
    resolve_on(&mut g, "Murder", ally);
    assert_eq!(g.counter_count(unit, CounterKind::PlusOne), 1);
    g.move_object(aura, Zone::Exile);
    assert_eq!(g.keywords(unit), Keywords::NONE);
    assert_eq!(stats(&g, unit), (3, 3));
}
#[test]
fn noncombat_damage_triggers_use_the_player_actually_damaged() {
    for name in ["Ophidian Eye", "Sigil of Sleep"] {
        for player in [P, Q] {
            let mut g = scenario(P);
            let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let own = put(&mut g, P, "Squire", Zone::Battlefield);
            let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let gift = play(&mut g, "Psionic Gift", Some(Target::Card(unit)));
            play(&mut g, name, Some(Target::Card(unit)));
            let grantor = g.object_ref(gift);
            act(
                &mut g,
                Action::AnnounceAttachedAbility {
                    grantor,
                    ability: 0,
                },
            );
            choose_targets(&mut g, &[Target::Player(player)]);
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            if name == "Sigil of Sleep" {
                let (valid, wrong) = if player == P {
                    (own, enemy)
                } else {
                    (enemy, own)
                };
                let action = Action::ChooseTarget {
                    target: Target::Card(valid),
                };
                crate::flows::checkpoint(&mut g, action);
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(wrong),
                    },
                );
                choose_targets(&mut g, &[Target::Card(valid)]);
                settle(&mut g);
                assert_eq!(g.object_view(valid).zone, Zone::Hand);
                assert!(g.on_battlefield(wrong));
            } else {
                if player == Q {
                    choose_when_ready(&mut g, Action::ChooseOptional { accept: true });
                }
                settle(&mut g);
                assert_eq!(
                    g.state.players[0].cards_drawn_this_turn,
                    u64::from(player == Q)
                );
            }
            assert_eq!(g.state.players[player.index()].life, 19);
        }
    }
}
#[test]
fn prevention_artifacts_and_granted_abilities_absorb_only_one_point() {
    for name in ["Squee's Toy", "Amulet of Kroog", "Healer's Headdress"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
        let source = play(&mut g, name, None);
        let target = Some(Target::Card(unit));
        if name == "Healer's Headdress" {
            let helper = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            activate(&mut g, source, 0, target);
            assert_eq!(stats(&g, unit), (5, 7));
            g.state.step = Step::BeginCombat;
            reject(
                &mut g,
                Action::AnnounceActivate {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            activate(&mut g, source, 1, Some(Target::Card(helper)));
            assert_eq!(stats(&g, unit), (5, 5));
            assert_eq!(stats(&g, helper), (2, 4));
            granted(&mut g, source, 2, target);
            assert!(g.object_view(helper).tapped);
        } else {
            activate(&mut g, source, 0, target);
            assert!(g.object_view(source).tapped);
        }
        g.move_object(source, Zone::Exile);
        resolve_on(&mut g, "Shock", unit);
        assert_eq!(g.object_view(unit).damage, 1);
        resolve_on(&mut g, "Shock", unit);
        assert_eq!(g.object_view(unit).damage, 3);
    }
}
#[test]
fn constellation_and_resolve_prevent_all_damage_until_cleanup() {
    for name in ["Djeru's Resolve", "Harvestguard Alseids"] {
        let mut g = scenario(P);
        let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.state.objects[unit as usize].tapped = true;
        let spell = put(&mut g, P, name, Zone::Hand);
        let resolve = name == "Djeru's Resolve";
        if resolve {
            let mut copy = g.clone();
            pay_activation(&mut copy, spell, 0, [0, 0, 0, 0, 0, 2], None);
            settle(&mut copy);
            assert_eq!(copy.hand_count(P), 1);
            assert!(copy.object_view(unit).tapped);
            cast(&mut g, spell, Some(Target::Card(unit)));
        } else {
            cast(&mut g, spell, None);
            super::keywords::triggered(&mut g, &[Target::Card(unit)]);
            let enchantment = put(&mut g, P, "Goblin War Drums", Zone::Hand);
            cast(&mut g, enchantment, None);
            super::keywords::triggered(&mut g, &[Target::Card(spell)]);
            resolve_on(&mut g, "Shock", spell);
            assert_eq!(g.object_view(spell).damage, 0);
        }
        settle(&mut g);
        assert_eq!(g.object_view(unit).tapped, !resolve);
        for _ in 0..2 {
            resolve_on(&mut g, "Shock", unit);
            assert_eq!(g.object_view(unit).damage, 0);
        }
        g.finish_cleanup();
        g.finish_cleanup();
        g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
        g.state.active = P;
        g.state.step = Step::Main1;
        g.state.pending = Pending::Priority;
        g.state.priority = P;
        resolve_on(&mut g, "Shock", unit);
        assert_eq!(g.object_view(unit).damage, 2);
    }
}
#[test]
fn orims_touch_spends_the_remaining_shield_across_multiple_hits() {
    for paid in [false, true] {
        let mut g = scenario(P);
        kicker(&mut g, "Orim's Touch", paid, &[Target::Player(Q)], &[]);
        settle(&mut g);
        for hit in 1_i128..=3 {
            let spell = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, spell, Some(Target::Player(Q)));
            settle(&mut g);
            let blocked = if paid { 2 } else { 1 };
            assert_eq!(g.state.players[1].life, 20 - 2 * (hit - blocked).max(0));
        }
    }
}
#[test]
fn prevent_outgoing_combat_damage_for_only_the_chosen_attackers() {
    for (name, paid) in [
        ("Fend Off", false),
        ("Falling Timber", false),
        ("Falling Timber", true),
    ] {
        let mut g = scenario(P);
        let [a, b, c] = [0; 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
        if name == "Fend Off" {
            let card = put(&mut g, P, name, Zone::Hand);
            let mut cycled = g.clone();
            pay_activation(&mut cycled, card, 0, [0, 0, 0, 0, 0, 2], None);
            settle(&mut cycled);
            assert_eq!(cycled.state.players[0].cards_drawn_this_turn, 1);
            cast(&mut g, card, Some(Target::Card(a)));
        } else {
            let land = put(&mut g, P, "Island", Zone::Battlefield);
            kicker(
                &mut g,
                name,
                paid,
                &[Target::Card(a), Target::Card(b)][..1 + usize::from(paid)],
                &[land],
            );
        }
        settle(&mut g);
        crate::flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in [a, b, c] {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        crate::flows::advance(&mut g, |g| g.state.step == Step::EndCombat);
        assert_eq!(g.state.players[1].life, if paid { 18 } else { 16 });
    }
}
#[test]
fn ebony_horse_untaps_a_blocked_attacker_and_protects_both_combatants() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let source = play(&mut g, "Ebony Horse", None);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    crate::flows::attack(&mut g, attacker);
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    assert!(g.object_view(attacker).tapped);
    activate(&mut g, source, 0, Some(Target::Card(attacker)));
    assert!(!g.object_view(attacker).tapped);
    crate::flows::advance(&mut g, |g| g.state.step == Step::EndCombat);
    for unit in [attacker, blocker] {
        assert!(g.on_battlefield(unit));
        assert_eq!(g.object_view(unit).damage, 0);
    }
}
