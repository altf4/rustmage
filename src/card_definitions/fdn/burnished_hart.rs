pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            2,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};
