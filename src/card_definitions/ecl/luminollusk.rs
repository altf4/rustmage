pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
    )])],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
