pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Multiple {
            value: &AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(Keywords::FLYING)),
            factor: 2,
        },
    )])],
    ..CardRules::EMPTY
};
