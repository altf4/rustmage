use super::interoperability::{finish_resolution, take};
use super::observed::*;
use crate::support::{cast, put, reject, scenario, stats};
use rustmage_core::{cards::*, engine::*};

#[test]
fn temporary_strength_untaps_an_enemy_and_a_duel_requires_only_a_possible_block() {
    let p = Player::P1;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[enemy as usize].tapped = true;
    let strength = staged(&mut g, p, 8594, Zone::Hand);
    cast(&mut g, strength, Some(Target::Card(enemy)));
    finish_resolution(&mut g);
    assert_eq!(stats(&g, enemy), (5, 5));
    assert!(!g.object_view(enemy).tapped);
    assert!(g.object_view(enemy).keywords.contains(Keywords::TRAMPLE));

    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let duel = staged(&mut g, p, 8598, Zone::Hand);
    cast(&mut g, duel, Some(Target::Card(attacker)));
    finish_resolution(&mut g);
    assert_eq!(stats(&g, attacker), (5, 5));
    let next = g.state.turn + 1;
    let mut expires = g.clone();
    reach(&mut expires, |v| v.turn == next && v.step == Step::Main1);
    assert_eq!(stats(&expires, enemy), (3, 3));
    assert_eq!(stats(&expires, attacker), (2, 2));
    assert!(
        !expires
            .object_view(enemy)
            .keywords
            .contains(Keywords::TRAMPLE)
    );

    for available in [false, true] {
        let mut branch = g.clone();
        branch.state.objects[enemy as usize].tapped = !available;
        attackers(&mut branch, &[attacker]);
        reach(&mut branch, |v| {
            v.step == Step::Blockers
                && v.viewer == p.other()
                && (v.actions.contains(&Action::FinishBlockers)
                    || v.actions.contains(&Action::Block {
                        blocker: enemy,
                        attacker,
                    }))
        });
        assert_eq!(
            branch.legal_actions().contains(&Action::FinishBlockers),
            !available
        );
        if available {
            take(
                &mut branch,
                Action::Block {
                    blocker: enemy,
                    attacker,
                },
            );
        }
        take(&mut branch, Action::FinishBlockers);
        reach(&mut branch, |v| v.step == Step::CombatDamage);
        assert_eq!(
            branch.observe(p).players[p.other().index()].life,
            if available { 20 } else { 15 }
        );
    }
}

#[test]
fn changing_the_druids_controller_switches_both_type_and_base_stats_under_its_counter() {
    let p = Player::P0;
    let mut g = scenario(p);
    let druid = staged(&mut g, p, 8597, Zone::Battlefield);
    g.set_counters(druid, Counters::of(CounterKind::PlusOne, 1));
    let main = g.object_view(druid);
    assert_eq!(stats(&g, druid), (5, 3));
    assert!(g.has_subtype(druid, "Bear"));
    for old in ["Human", "Elf", "Druid"] {
        assert!(!g.has_subtype(druid, old));
    }
    let turn = g.state.turn + 1;
    reach(&mut g, |v| v.turn == turn && v.step == Step::Main1);
    assert_eq!(stats(&g, druid), (3, 5));
    for original in ["Human", "Elf", "Druid"] {
        assert!(g.has_subtype(druid, original));
    }
    assert!(!g.has_subtype(druid, "Bear"));
    g.state.players[p.other().index()].mana = [0, 2, 0, 0, 0, 4];
    let aura = put(&mut g, p.other(), "Confiscate", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(druid)));
    finish_resolution(&mut g);
    assert_eq!(g.object_view(druid).controller, p.other());
    assert_eq!(g.object_view(druid).reference, main.reference);
    assert_eq!(stats(&g, druid), (5, 3));
    assert!(g.has_subtype(druid, "Bear"));
}

#[test]
fn the_paid_prowler_ability_unlocks_an_immediate_attack_and_resets_next_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    let wolf = staged(&mut g, p, 8599, Zone::Hand);
    cast(&mut g, wolf, None);
    finish_resolution(&mut g);
    let mut idle = g.clone();
    reach_action(&mut idle, Action::FinishAttackers);
    assert!(
        !idle
            .legal_actions()
            .contains(&Action::Attack { card: wolf })
    );
    let before = stats(&g, wolf);
    take(&mut g, activate(wolf));
    pay(&mut g);
    finish_resolution(&mut g);
    assert_eq!(stats(&g, wolf), (before.0 + 2, before.1 + 2));
    assert!(g.object_view(wolf).keywords.contains(Keywords::HASTE));
    reject(&mut g, activate(wolf));
    attackers(&mut g, &[wolf]);
    assert!(g.observe(p.other()).attackers.contains(&wolf));
    let next = g.state.turn + 1;
    reach(&mut g, |v| {
        v.turn == next && v.step == Step::Main1 && v.viewer == p
    });
    assert_eq!(stats(&g, wolf), before);
    assert!(!g.object_view(wolf).keywords.contains(Keywords::HASTE));
    // The priority window belongs to the nonactive player. Supply the cost through lands.
    for name in ["Forest", "Island"] {
        let land = put(&mut g, p, name, Zone::Battlefield);
        take(&mut g, Action::TapMana { card: land });
    }
    take(&mut g, activate(wolf));
    pay(&mut g);
    finish_resolution(&mut g);
    assert!(g.object_view(wolf).keywords.contains(Keywords::HASTE));
}

#[test]
fn basilisk_damage_kills_a_larger_blocker_only_if_damage_was_dealt() {
    let p = Player::P0;
    let mut root = scenario(p);
    let source = staged(&mut root, p, 8627, Zone::Battlefield);
    let blocker = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    attackers(&mut root, &[source]);
    let block = Action::Block {
        blocker,
        attacker: source,
    };
    reach_action(&mut root, block.clone());
    take(&mut root, block);
    take(&mut root, Action::FinishBlockers);
    for prevented in [false, true] {
        let mut g = root.clone();
        if prevented {
            let fog = put(&mut g, p, "Fog of War", Zone::Hand);
            g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 2];
            cast(&mut g, fog, None);
            finish_resolution(&mut g);
        }
        reach(&mut g, |v| v.step == Step::CombatDamage);
        let zone = if prevented {
            Zone::Battlefield
        } else {
            Zone::Graveyard
        };
        assert_eq!(g.object_view(source).zone, zone);
        assert_eq!(g.object_view(blocker).zone, zone);
    }
}

#[test]
fn a_new_flying_lifelinker_evades_a_ground_block_and_each_dealer_creates_its_own_treasures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = staged(&mut g, p, 8635, Zone::Hand);
    cast(&mut g, dragon, None);
    finish_resolution(&mut g);
    let provider = staged(&mut g, p, 8617, Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let ground = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    attackers(&mut g, &[dragon, other]);
    reach_action(&mut g, Action::FinishBlockers);
    assert!(!g.legal_actions().contains(&Action::Block {
        blocker: ground,
        attacker: dragon
    }));
    assert!(g.legal_actions().contains(&Action::Block {
        blocker: ground,
        attacker: other
    }));
    take(&mut g, Action::FinishBlockers);
    let damage = reach(&mut g, |v| {
        v.step == Step::CombatDamage && v.stack.len() == 2
    });
    assert!(
        damage
            .stack
            .iter()
            .all(|item| item.source().is_some_and(|s| s.id == provider))
    );
    assert_eq!(damage.players[p.index()].life, 24);
    assert_eq!(damage.players[p.other().index()].life, 14);
    assert!(tokens(&g, p, 5302).is_empty());
    pass_pair(&mut g);
    assert!([2, 4].contains(&tokens(&g, p, 5302).len()));
    finish_resolution(&mut g);
    assert_eq!(tokens(&g, p, 5302).len(), 6);
}
