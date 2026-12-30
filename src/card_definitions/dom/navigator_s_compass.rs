pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::your_permanent(LAND_KIND)),
        &[Instruction::AddTargetBasicLandTypeUntilCleanup],
    )],
    ..CardRules::EMPTY
};
