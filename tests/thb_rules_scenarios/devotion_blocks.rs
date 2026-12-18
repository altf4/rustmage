//! Blocking requirements and triggers for each exact attacker-blocker pair.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const D: Player = Player::P1;
const LURE: CardRules = CardRules {
    effect: Effect::Creature(10, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::EventObjectController, 1)],
    }],
    ..CardRules::EMPTY
};
const SHIELD: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(
            &TriggerCondition::SelfBlocksOrBecomesBlockedByCreatureWithKeyword(
                Keywords::DEATHTOUCH,
            ),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn attack(g: &mut Game, attackers: &[CardId]) {
    g.begin_step(Step::BeginCombat);
    act(g, Action::Pass);
    act(g, Action::Pass);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn each_legal_blocker_is_required_and_draws_for_its_current_or_last_controller() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &LURE)]);
    let mut g = scenario(P);
    let attacker = spawn(&mut g, P, Card::HillGiant, Zone::Battlefield);
    let other = spawn(&mut g, P, Card::GrizzlyBears, Zone::Battlefield);
    let a = spawn(&mut g, D, Card::GrizzlyBears, Zone::Battlefield);
    let b = spawn(&mut g, D, Card::GrizzlyBears, Zone::Battlefield);
    let tapped = spawn(&mut g, D, Card::GrizzlyBears, Zone::Battlefield);
    g.state.objects[tapped as usize].tapped = true;
    attack(&mut g, &[attacker, other]);
    reject(&mut g, Action::FinishBlockers);
    reject(
        &mut g,
        Action::Block {
            blocker: a,
            attacker: other,
        },
    );
    branch(
        &mut g,
        Action::Block {
            blocker: a,
            attacker,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    branch(
        &mut g,
        Action::Block {
            blocker: b,
            attacker,
        },
    );
    branch(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.ordering_triggers.len(), 2);
    g.change_controller(g.object_ref(b), P);
    g.move_object(b, Zone::Exile);
    g.move_object(b, Zone::Battlefield);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.hand_count(D), 1);
    assert_eq!(g.hand_count(P), 1);
}

#[test]
fn competing_lures_allow_either_legal_pair_and_menace_can_prevent_a_lone_block() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &LURE)]);
    let mut g = scenario(P);
    let a = spawn(&mut g, P, Card::HillGiant, Zone::Battlefield);
    let b = spawn(&mut g, P, Card::HillGiant, Zone::Battlefield);
    let blocker = spawn(&mut g, D, Card::GrizzlyBears, Zone::Battlefield);
    let mut restricted = g.clone();
    attack(&mut g, &[a, b]);
    for attacker in [a, b] {
        let mut child = g.clone();
        branch(&mut child, Action::Block { blocker, attacker });
        branch(&mut child, Action::FinishBlockers);
    }
    restricted.grant_keyword_effects(&[a], restricted.object_ref(a), Keywords::MENACE);
    attack(&mut restricted, &[a, b]);
    reject(
        &mut restricted,
        Action::Block {
            blocker,
            attacker: a,
        },
    );
    branch(
        &mut restricted,
        Action::Block {
            blocker,
            attacker: b,
        },
    );
    branch(&mut restricted, Action::FinishBlockers);
}
#[test]
fn equipment_grants_an_untargeted_trigger_to_the_creature_on_both_sides_of_a_pair() {
    let equipment = Card::from_name("Swiftfoot Boots").unwrap();
    let _scope = fixture_rules::activate(&[(equipment, &SHIELD)]);
    for defending in [false, true] {
        let mut g = scenario(P);
        let attacker = spawn(&mut g, P, Card::HillGiant, Zone::Battlefield);
        let blocker = spawn(&mut g, D, Card::GrizzlyBears, Zone::Battlefield);
        let (equipped, opposing) = if defending {
            (blocker, attacker)
        } else {
            (attacker, blocker)
        };
        let shield = spawn(&mut g, P, equipment, Zone::Battlefield);
        g.state.objects[shield as usize].attached_to = Some(g.object_ref(equipped));
        attack(&mut g, &[attacker]);
        let mut ordinary = g.clone();
        act(&mut ordinary, Action::Block { blocker, attacker });
        act(&mut ordinary, Action::FinishBlockers);
        assert!(ordinary.state.stack.is_empty());
        g.grant_keyword_effects(
            &[opposing],
            g.object_ref(opposing),
            Keywords::DEATHTOUCH.union(Keywords::HEXPROOF),
        );
        branch(&mut g, Action::Block { blocker, attacker });
        branch(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.stack.len(), 1);
        let trigger = &g.state.stack[0];
        assert!(trigger.targets.is_empty());
        assert_eq!(trigger.controller, if defending { D } else { P });
        assert_eq!(trigger.source.unwrap().object, g.object_ref(equipped));
        g.move_object(shield, Zone::Graveyard);
        let mut blink = g.clone();
        blink.move_object(opposing, Zone::Exile);
        blink.move_object(opposing, Zone::Battlefield);
        settle(&mut blink);
        assert_eq!(blink.object_view(opposing).zone, Zone::Battlefield);
        settle(&mut g);
        assert_eq!(g.object_view(opposing).zone, Zone::Graveyard);
    }
}
