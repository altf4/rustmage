pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::dies(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::DeathEventPower,
    )])],
    ..CardRules::EMPTY
};
