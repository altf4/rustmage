pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::LAND),
        &[Instruction::SetTargetBasicLandTypeUntilCleanup],
    )],
    ..CardRules::EMPTY
};
