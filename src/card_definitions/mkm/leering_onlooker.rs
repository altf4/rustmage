pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2]))
            },
            &[Instruction::create_tapped_tokens(Card(5276), 2)],
        )
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
