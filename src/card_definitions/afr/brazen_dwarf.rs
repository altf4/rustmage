pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouRolledDice,
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],

    ..CardRules::EMPTY
};
