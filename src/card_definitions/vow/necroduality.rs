pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::nontoken_subtypes(&["Zombie"])),
        &[Instruction::copy_tokens(Subject::Entering, 1)],
    )],
    ..CardRules::EMPTY
};
