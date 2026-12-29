pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
