pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Villain"])),
        &[Instruction::connive(Subject::Source, 1)],
    )],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
