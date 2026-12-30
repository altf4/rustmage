pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Multiple {
            value: &AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Gate"),
                ..CountFilter::controlled(0)
            })),
            factor: 2,
        },
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
