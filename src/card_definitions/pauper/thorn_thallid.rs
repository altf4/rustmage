pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),

    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Spore,
            1,
        )],
    )],

    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            remove: Some((Some(CounterKind::Spore), 3)),
            ..ActivationCost::ZERO
        },
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
