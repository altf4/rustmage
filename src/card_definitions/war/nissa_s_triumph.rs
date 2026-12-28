pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 64,
                        exclude: 0,
                        subtype: Some("Nissa"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    }),
                    minimum: Some(1),
                    maximum: None,
                },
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
