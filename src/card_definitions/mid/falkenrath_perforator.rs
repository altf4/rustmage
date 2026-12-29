pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[Instruction::damage_players(PlayerSet::EventPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
