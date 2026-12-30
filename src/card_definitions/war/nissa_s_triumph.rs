pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Nissa"),
                        ..CountFilter::controlled(PLANESWALKER_KIND)
                    }),
                    1,
                ),
                skip: 2,
            },
            Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::Land, 3)),
            Instruction::Skip(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Forest")]),
                2,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
