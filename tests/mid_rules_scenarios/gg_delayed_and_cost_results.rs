use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::CaptureEntryResult,
            Instruction::BlinkFollowingPublicMove { all_groups: false },
            Instruction::PutCountersOnOwnEntryResults {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::TapOtherEntryResults,
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn blink_checks_the_new_objects_controller_and_applies_counter_or_tap_after_entry() {
    let _r = fixture_rules::activate(&[(Card::Shock, &BLINK)]);
    let p = Player::P0;
    for owner in [p, p.other()] {
        let mut g = scenario(p);
        let subject = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
        let before = g.object_ref(subject);
        g.record_control(before, owner.other(), None);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(subject)));
        settle(&mut g);
        assert_ne!(g.object_ref(subject), before);
        assert_eq!(g.object_view(subject).controller, owner);
        assert_eq!(g.object_view(subject).tapped, owner != p);
        assert_eq!(
            g.counter_count(subject, CounterKind::PlusOne),
            u64::from(owner == p)
        );
    }
}

const LIESA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: true,
                nontoken: true,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn end_step_returns_the_exact_dead_card_to_its_owner_after_the_observer_has_left() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &LIESA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let stolen = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.record_control(g.object_ref(stolen), p, None);
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(stolen)));
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Graveyard);
    g.move_object(source, Zone::Hand);
    let mut stale = g.clone();
    stale.move_object(stolen, Zone::Exile);
    stale.move_object(stolen, Zone::Graveyard);
    for (mut branch, destination) in [(stale, Zone::Graveyard), (g, Zone::Hand)] {
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(&mut branch);
        assert_eq!(branch.object_view(stolen).owner, p.other());
        assert_eq!(branch.object_view(stolen).zone, destination);
    }
}

const COBBLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenSizedFromSacrificedPower {
            token: Card::GrizzlyBears,
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeRange { minimum: 0 },
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NEGATIVE: CardRules = CardRules {
    effect: Effect::Creature(-1, 2),
    ..CardRules::EMPTY
};
#[test]
fn a_copied_spell_uses_the_paid_signed_total_without_sacrificing_again() {
    let _r = fixture_rules::activate(&[
        (Card::Shock, &COBBLE),
        (Card::from_name("Bear Cub").unwrap(), &NEGATIVE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let positive = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let negative = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let copy = put(&mut g, p, "Teach by Example", Zone::Hand);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, copy, None);
    settle(&mut g);
    act(&mut g, Action::AnnounceCast { card: spell });
    let empty = g.snapshot();
    for ids in [&[][..], &[positive, negative][..]] {
        g.restore(&empty).unwrap();
        for &id in ids {
            let object = g.object_ref(id);
            act(&mut g, Action::ChooseAdditionalCost { object });
        }
        act(&mut g, Action::FinishAdditionalCostGroup);
        pay(&mut g);
        let frozen = if ids.is_empty() { 0 } else { 2 };
        let original = g
            .state
            .stack
            .iter()
            .find(|item| item.source.is_some_and(|s| s.id == spell))
            .unwrap();
        assert_eq!(original.sacrificed_power.as_deref(), Some(&frozen));
        for _ in 0..24 {
            if g.state.stack.is_empty()
                && g.state.resolving.is_none()
                && g.state.pending == Pending::Priority
            {
                break;
            }
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::Pass | Action::PutTrigger { .. } | Action::FinishStackTargets
                )
            });
        }
        let tokens: Vec<_> = g
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
            .map(|(i, _)| i as CardId)
            .collect();
        assert_eq!(tokens.len(), if ids.is_empty() { 0 } else { 2 });
        for id in tokens {
            assert_eq!(stats(&g, id), (2, 2));
        }
    }
}
