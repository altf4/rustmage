pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlockedByArtifactCreature,
        &[Instruction::destroy_permanent(Subject::Event)],
    )],
    ..CardRules::EMPTY
};
