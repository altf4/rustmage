pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
