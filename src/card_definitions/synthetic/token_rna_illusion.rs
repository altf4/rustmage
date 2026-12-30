pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreature,
        &[Instruction::PreventNextControllerUntap(Subject::Entering)],
    )],
    ..CardRules::EMPTY
};
