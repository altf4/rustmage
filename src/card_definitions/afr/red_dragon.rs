pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::damage_players(
        PlayerSet::Opponent,
        4,
    )])],

    ..CardRules::EMPTY
};
