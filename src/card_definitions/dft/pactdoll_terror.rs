// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_ARTIFACT_ENTERS,
        &[Instruction::lose_and_gain_life(1)],
    )],
    ..CardRules::EMPTY
};
