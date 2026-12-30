pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            costs: &[ResolutionCost::generic(AmountValue::Sum(&[
                AmountValue::Fixed(2),
                AmountValue::Multiple {
                    factor: 2,
                    value: &AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter::graveyard(CastRelation::Any, 0),
                        name: "Rune Snag",
                    }),
                },
            ]))],
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
