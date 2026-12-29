pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::MayPutHandLand {
            tapped: false,
            skip: 0,
        }],
    )],
    ..CardRules::EMPTY
};
