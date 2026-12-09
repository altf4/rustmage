pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayRemoveSourceCounter {
                kind: CounterKind::Oil,
                skip: 3,
            },
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Oil,
                skip: 2,
            },
            Instruction::UntapSource,
            Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            },
        ],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 2)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
