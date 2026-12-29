pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            costs: &[ResolutionCost::generic(AmountValue::Multiple {
                factor: 2,
                value: &AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Wizard"),
                    ..CountFilter::battlefield(CastRelation::Any, 0)
                })),
            })],
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
