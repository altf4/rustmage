pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::damage_players(PlayerSet::Opponent, 1),
        Instruction::gain_life(1),
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
