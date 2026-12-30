pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::your_permanent(LAND_KIND)),
        &[Instruction::SetTargetBasicLandTypeUntilCleanup],
    )],
    ..CardRules::EMPTY
};
