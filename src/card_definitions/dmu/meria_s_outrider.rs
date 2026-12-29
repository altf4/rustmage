pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::enters(&[Instruction::DamagePlayers(
        PlayerSet::Opponent,
        AmountValue::Stat(StatValue::ControllerDomain),
    )])],
    ..CardRules::EMPTY
};
