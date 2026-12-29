pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Devotion(ChoiceColor::Green)),
    )])],
    ..CardRules::EMPTY
};
