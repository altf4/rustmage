pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::ZERO
            },
            &[Instruction::TransformSource],
        )
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
