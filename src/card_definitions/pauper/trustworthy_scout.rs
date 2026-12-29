pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Name("Trustworthy Scout"),
                1,
            ))],
        )
    }],
    ..CardRules::EMPTY
};
