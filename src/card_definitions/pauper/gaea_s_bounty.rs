pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Forest"),
            2,
        ))],
    ),
    ..CardRules::EMPTY
};
