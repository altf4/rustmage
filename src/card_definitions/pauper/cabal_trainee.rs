pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, 0)],
    )],
    ..CardRules::EMPTY
};
