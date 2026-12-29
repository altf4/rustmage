pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(2),
                AmountValue::Multiple {
                    factor: 2,
                    value: &AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter {
                            zone: CountZone::Graveyard,
                            relation: -1,
                            kind: 0,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        },
                        name: "Rune Snag",
                    }),
                },
            ]),
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
