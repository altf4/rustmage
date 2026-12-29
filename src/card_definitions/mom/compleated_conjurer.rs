pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTransforms,
        &[Instruction::exile_and_play_through_next_turn(1)],
    )],
    ..CardRules::EMPTY
};
