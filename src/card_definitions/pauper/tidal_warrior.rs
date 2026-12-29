pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::LAND),
        &[Instruction::SetFixedBasicLandTypeUntilCleanup(
            BasicLandType::Island,
        )],
    )],
    ..CardRules::EMPTY
};
