pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5266), 1)],
        )
    }],
    ..CardRules::EMPTY
};
