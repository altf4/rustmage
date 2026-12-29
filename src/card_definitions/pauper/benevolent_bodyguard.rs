pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::PROTECTION_FROM_COLOR],
    )],
    ..CardRules::EMPTY
};
