pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::create_tapped_tokens(
                Card::from_catalogue_id(5472),
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
