pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::PreventDamageFromTargetsThisTurn { combat_only: true }],
    )],
    ..CardRules::EMPTY
};
