pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),

    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnUpkeep,
        ..ActivatedAbility::battlefield(
            ActivationCost::ZERO.with_self_sacrifice(),
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(3)],
        )
    }],
    ..CardRules::EMPTY
};
