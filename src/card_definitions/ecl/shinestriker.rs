pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Colors(CountFilter::controlled(0))),
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
