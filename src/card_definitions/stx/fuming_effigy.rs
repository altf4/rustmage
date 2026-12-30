pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsLeaveGraveyard(0),
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    ..CardRules::EMPTY
};
