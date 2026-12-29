pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(2),
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Faerie"),
                    ..CountFilter::controlled(0)
                })),
            ]),
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
