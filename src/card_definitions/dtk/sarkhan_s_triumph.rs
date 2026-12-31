pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::Kinds(CREATURE_KIND),
                SearchFilter::Subtype("Dragon"),
            ]),
            1,
        ))],
    ),

    ..CardRules::EMPTY
};
