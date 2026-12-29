pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::Charge, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::SourceCounterQuantity(CounterKind::Charge),
        )],
    )],
    ..CardRules::EMPTY
};
