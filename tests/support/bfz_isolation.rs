use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    *,
};

pub(super) const ISOLATION: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 2,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::Isolation),
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            0,
            TargetRule::Object(ObjectTarget {
                relation: TargetRelation::Opponent,
                nonland: true,
                ..ObjectTarget::ANY
            }),
        ),
        program: &[
            Instruction::UpToTargets(AmountValue::SourceCounterQuantity(CounterKind::Isolation)),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    ..CardRules::EMPTY
};
