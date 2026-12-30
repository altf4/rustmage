pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::ControlledCreaturesDiedThisTurn),
    )])],
    ..CardRules::EMPTY
};
