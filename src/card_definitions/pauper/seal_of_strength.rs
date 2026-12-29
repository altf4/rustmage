pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 3, 3)],
    )],
    ..CardRules::EMPTY
};
