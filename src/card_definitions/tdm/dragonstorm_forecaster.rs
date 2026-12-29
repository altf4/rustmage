pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[
                SearchFilter::Name("Dragonstorm Globe"),
                SearchFilter::Name("Boulderborn Dragon"),
            ]),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
