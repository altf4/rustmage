pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOnePlusTwo,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
