pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::dies(&[Instruction::damage_players(
        PlayerSet::Opponent,
        2,
    )])],
    deck_limit: None,
    ..CardRules::EMPTY
};
