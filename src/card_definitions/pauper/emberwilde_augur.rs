pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),

    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnUpkeep,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(3)],
        )
    }],
    ..CardRules::EMPTY
};
