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
            Instruction::Search(SearchSpec {
                filter: SearchFilter::Land,
                maximum: 3,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            }),
            Instruction::Skip(1),
            Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::BasicLand,
                    SearchFilter::Subtype("Forest"),
                ]),
                maximum: 2,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
