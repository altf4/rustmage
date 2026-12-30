pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)).with_self_sacrifice(),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            2,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};
