// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::Land, 2, true)),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Desert"),
                    ..CountFilter::controlled(LAND_KIND)
                })),
                minimum: 3,
                skip: 1,
            },
            Instruction::create_tokens(Card(5258), 2),
        ],
    ),
    ..CardRules::EMPTY
};
