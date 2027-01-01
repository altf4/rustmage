pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::DamagePlayers(
        PlayerSet::Opponent,
        AmountValue::Stat(StatValue::Devotion(ChoiceColor::Red)),
    )])],
    ..CardRules::EMPTY
};
