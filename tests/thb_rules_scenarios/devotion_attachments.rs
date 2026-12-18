//! A sacrificed attachment uses its last exact recipient through the end step.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const WINGS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::CANT_BE_BLOCKED,
            },
            Instruction::SacrificeAttachedAtNextEndStep,
        ],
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

#[test]
fn delayed_sacrifice_follows_last_incarnation_and_requires_control_when_it_resolves() {
    let equipment = Card::from_name("Swiftfoot Boots").unwrap();
    let _scope = fixture_rules::activate(&[(equipment, &WINGS)]);
    let p = Player::P0;
    for owner in [None, Some(p), Some(p.other())] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, equipment, Zone::Battlefield);
        let target = put(&mut g, owner.unwrap_or(p), "Bear Cub", Zone::Battlefield);
        g.state.objects[source as usize].attached_to = owner.map(|_| g.object_ref(target));
        g.grant_keyword_effects(&[target], g.object_ref(target), Keywords::HEXPROOF);
        branch(
            &mut g,
            Action::Activate {
                card: source,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                target: None,
            },
        );
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert!(g.state.stack.last().unwrap().targets.is_empty());
        let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.move_object(source, Zone::Battlefield);
        g.state.objects[source as usize].attached_to = Some(g.object_ref(other));
        let mut early_blink = g.clone();
        early_blink.move_object(target, Zone::Exile);
        early_blink.move_object(target, Zone::Battlefield);
        settle(&mut early_blink);
        assert!(
            !early_blink
                .keywords(target)
                .contains(Keywords::CANT_BE_BLOCKED)
        );
        settle(&mut g);
        assert_eq!(
            g.keywords(target).contains(Keywords::CANT_BE_BLOCKED),
            owner.is_some()
        );
        assert!(!g.keywords(other).contains(Keywords::CANT_BE_BLOCKED));
        g.begin_step(Step::End);
        g.give_priority();
        g.prepare_triggers();
        if let Some(owner) = owner {
            let trigger = g.state.stack.last().unwrap();
            assert_eq!(trigger.controller, p);
            assert!(trigger.targets.is_empty());
            let mut blink = g.clone();
            blink.move_object(target, Zone::Exile);
            blink.move_object(target, Zone::Battlefield);
            settle(&mut blink);
            assert_eq!(blink.object_view(target).zone, Zone::Battlefield);
            settle(&mut g);
            assert_eq!(
                g.object_view(target).zone,
                if owner == p {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        } else {
            assert!(g.state.stack.is_empty());
        }
        assert_eq!(g.object_view(other).zone, Zone::Battlefield);
    }
}
