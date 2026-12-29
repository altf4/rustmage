pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Devotion(ChoiceColor::Green)),
    )])],
    ..CardRules::EMPTY
};
