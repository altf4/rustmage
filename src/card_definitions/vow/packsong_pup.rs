pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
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
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::dies(&[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DeathEventPower,
        )]),
    ],
    ..CardRules::EMPTY
};
