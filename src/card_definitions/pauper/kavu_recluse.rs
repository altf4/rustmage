pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::LAND),
        &[Instruction::SetFixedBasicLandTypeUntilCleanup(
            BasicLandType::Forest,
        )],
    )],
    ..CardRules::EMPTY
};
