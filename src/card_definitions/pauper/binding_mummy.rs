pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Zombie"])),
        targets: one(TargetRule::ARTIFACT_OR_CREATURE),
        program: &[Instruction::may(1), Instruction::Tap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
