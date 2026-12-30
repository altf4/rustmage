pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::PLAYER),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
