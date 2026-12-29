// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    enters: InitialCounters {
        minus_one: 3,
        plus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::SourceCounters(CounterKind::MinusOne),
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        subtype: Some("Elf"),
                        ..CountFilter::in_your_graveyard(0)
                    }),
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_END_STEP,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveSourceCounterIfAny {
            kind: CounterKind::MinusOne,
            skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
