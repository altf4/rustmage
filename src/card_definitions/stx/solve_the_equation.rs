pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Kinds(INSTANT_OR_SORCERY),
            1,
        ))],
    ),
    ..CardRules::EMPTY
};
