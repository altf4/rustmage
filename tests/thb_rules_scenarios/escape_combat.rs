//! Untargeted damage actors and the lifetime of resolved combat prohibitions.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PermanentsDealPowerDamageToThemselves(&[
            BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: Some(true),
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const DEALER: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};

#[test]
fn only_currently_tapped_creatures_deal_their_own_power_to_themselves() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BATCH), (Card::HillGiant, &DEALER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let shielded = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let untapped = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let card = put(&mut g, p, "Shock", Zone::Hand);
    g.state.objects[own as usize].gained_keywords = Keywords::LIFELINK;
    g.add_counter(shielded, CounterKind::Shield, 1);
    for id in [other, shielded, untapped, land] {
        g.state.objects[id as usize].tapped = true;
    }
    let own_ref = g.object_ref(own);
    let other_ref = g.object_ref(other);
    cast(&mut g, card, None);
    g.state.objects[untapped as usize].tapped = false;
    g.state.objects[own as usize].tapped = true;
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life, 22);
    for id in [shielded, untapped, land] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert_eq!(g.object_view(id).damage, 0);
    }
    assert_eq!(g.counter_count(shielded, CounterKind::Shield), 0);
    let history = g.observe(p).permanent_damage_history;
    assert_eq!(history.len(), 2);
    for (recipient, amount) in [(own_ref, 2), (other_ref, 1)] {
        assert!(history.iter().any(|hit| hit.source == recipient
            && hit.recipient == recipient
            && hit.amount == amount));
    }
}

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DuringOpponentsTurn(
            &TriggerCondition::PlayerAttacksWithAtLeast(2),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlocksThisCombat(Subject::Source)],
    }],
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, pending: Pending) {
    for _ in 0..20 {
        if g.state.pending == pending {
            return;
        }
        if let Some(range) = g.damage_assignment_range() {
            act(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            act(g, Action::Pass);
        }
    }
    panic!("expected {pending:?}");
}

#[test]
fn opponent_attack_threshold_prohibits_blocking_for_one_combat_and_one_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let alternate = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let first = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let later = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        reach(&mut g, Pending::Attackers);
        act(&mut g, Action::Attack { card: first });
        act(&mut g, Action::Attack { card: second });
        branch(&mut g, Action::FinishAttackers);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.stack[0].source.unwrap().id, blocker);
        assert!(g.observe(p).cannot_block_this_combat.is_empty());

        let mut blinked = g.clone();
        blinked.move_object(blocker, Zone::Exile);
        blinked.move_object(blocker, Zone::Battlefield);
        reach(&mut blinked, Pending::Blockers);
        branch(
            &mut blinked,
            Action::Block {
                blocker,
                attacker: first,
            },
        );

        settle(&mut g);
        assert_eq!(
            g.observe(p).cannot_block_this_combat,
            [g.object_ref(blocker)]
        );
        g.add_combat(false);
        reach(&mut g, Pending::Blockers);
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: first,
            },
        );
        assert!(g.legal_actions().contains(&Action::Block {
            blocker: alternate,
            attacker: first
        }));
        act(&mut g, Action::FinishBlockers);
        reach(&mut g, Pending::Attackers);
        assert!(g.observe(p).cannot_block_this_combat.is_empty());
        act(&mut g, Action::Attack { card: later });
        branch(&mut g, Action::FinishAttackers);
        assert!(g.state.stack.is_empty());
        reach(&mut g, Pending::Blockers);
        branch(
            &mut g,
            Action::Block {
                blocker,
                attacker: later,
            },
        );
    }
}
