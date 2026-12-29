pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
