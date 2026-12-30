pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::LAND),
            &[Instruction::SetTargetBasicLandTypeUntilCleanup],
        )
    }],
    ..CardRules::EMPTY
};
