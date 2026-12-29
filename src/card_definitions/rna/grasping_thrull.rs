pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::damage_players(PlayerSet::Opponent, 2),
        Instruction::gain_life(2),
    ])],
    ..CardRules::EMPTY
};
