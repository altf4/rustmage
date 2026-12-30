pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::LostLifeLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::dies(&[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DeathEventToughness,
        )]),
    ],
    ..CardRules::EMPTY
};
