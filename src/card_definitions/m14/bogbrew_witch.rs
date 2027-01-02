pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[
                SearchFilter::Name("Festering Newt"),
                SearchFilter::Name("Bubbling Cauldron"),
            ]),
            1,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};
