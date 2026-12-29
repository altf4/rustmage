// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::CountUnion(&[
                        CountFilter::controlled(LAND_KIND),
                        CountFilter {
                            subtype: Some("Treefolk"),
                            ..CountFilter::controlled(0)
                        },
                    ]),
                    7,
                ),
                skip: 1,
            },
            Instruction::create_tokens(Card(5420), 1),
        ],
    ),
    ..CardRules::EMPTY
};
