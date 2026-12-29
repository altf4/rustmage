pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
