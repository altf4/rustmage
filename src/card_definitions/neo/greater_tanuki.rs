pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            ))],
        )
    }],
    ..CardRules::EMPTY
};
