pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::put_counters(
            Subject::Attached,
            CounterKind::PlusOne,
            1,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::DoubleCounterKind {
                subject: Subject::Attached,
                kind: CounterKind::PlusOne,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
