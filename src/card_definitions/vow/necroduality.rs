pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::nontoken_subtypes(&["Zombie"])),
        &[Instruction::CreateCopyToken {
            subject: Subject::Entering,
            amount: 1,
        }],
    )],
    ..CardRules::EMPTY
};
