pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::Any),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
