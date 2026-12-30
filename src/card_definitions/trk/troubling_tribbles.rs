// Oracle and pinned XMage reviewed. Every token retains this upkeep trigger.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::CANT_BLOCK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::copy_tokens(Subject::Source, 1)],
    )],
    ..CardRules::EMPTY
};
