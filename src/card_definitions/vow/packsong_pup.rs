pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
                guard: StepGuard::at_least(
                    StatValue::CountUnion(&[
                        CountFilter {
                            subtype: Some("Wolf"),
                            other: true,
                            ..CountFilter::controlled(0)
                        },
                        CountFilter {
                            subtype: Some("Werewolf"),
                            other: true,
                            ..CountFilter::controlled(0)
                        },
                    ]),
                    1,
                ),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DeathEventPower,
            )],
        },
    ],
    ..CardRules::EMPTY
};
