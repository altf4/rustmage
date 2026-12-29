pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::nontoken_subtypes(&["Zombie"])),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyToken {
            subject: Subject::Entering,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
