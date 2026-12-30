pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black; 2]))
            },
            &[Instruction::create_tokens(Card(5258), 2)],
        )
    }],
    ..CardRules::EMPTY
};
