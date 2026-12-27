pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterUnlessPayScaled {
            amount: AmountValue::Multiple {
                factor: 2,
                value: &AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Wizard"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            },
            exile: false,
        }],
    ),
    ..CardRules::EMPTY
};
