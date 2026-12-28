// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::Land, 2, true)),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 2,
                    exclude: 0,
                    subtype: Some("Desert"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 3,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card(5258),
                amount: 2,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
