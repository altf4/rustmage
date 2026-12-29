pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::damage_players(PlayerSet::Controller, 1)],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
