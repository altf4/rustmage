pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    ..CardRules::EMPTY
};
