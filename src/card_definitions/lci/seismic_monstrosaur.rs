pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Mountain"),
                1,
            ))],
        ),
    ],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
