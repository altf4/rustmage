pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreature,
        &[Instruction::PreventNextControllerUntap(Subject::Entering)],
    )],
    ..CardRules::EMPTY
};
