pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::PLAYER),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
