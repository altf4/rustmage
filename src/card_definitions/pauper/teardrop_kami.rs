pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::may(1), Instruction::TapOrUntap],
    )],
    ..CardRules::EMPTY
};
