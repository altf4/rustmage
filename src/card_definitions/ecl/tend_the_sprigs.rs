// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::CountUnion(&[
                        CountFilter::controlled(2),
                        CountFilter {
                            subtype: Some("Treefolk"),
                            ..CountFilter::controlled(0)
                        },
                    ]),
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::create_tokens(Card(5420), 1),
        ],
    ),
    ..CardRules::EMPTY
};
