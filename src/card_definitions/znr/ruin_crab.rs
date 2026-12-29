pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::mill(PlayerSet::Opponent, 3)],
    )],
    ..CardRules::EMPTY
};
