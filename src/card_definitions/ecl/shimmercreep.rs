pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::DrainLifeScaled(
        AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
    )])],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
