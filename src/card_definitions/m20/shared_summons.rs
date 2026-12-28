pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDifferentNames(
            SearchSpec::reveal_to_hand(SearchFilter::Creature, 2),
        )],
    ),
    ..CardRules::EMPTY
};
