pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ARTIFACT_ENTERS,
        &Instruction::may_discard_to_draw(1, 1),
    )],
    ..CardRules::EMPTY
};
