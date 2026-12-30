pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(18254),
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
