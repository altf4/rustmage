pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Count(CountFilter {
            other: true,
            ..CountFilter::controlled(CREATURE_KIND)
        })),
    )])],
    ..CardRules::EMPTY
};
