pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 7),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksCreature,
        &[Instruction::PreventNextControllerUntap(Subject::Entering)],
    )],
    ..CardRules::EMPTY
};
