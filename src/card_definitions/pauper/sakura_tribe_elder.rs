pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};
