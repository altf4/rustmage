pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};
