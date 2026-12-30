pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Ally"])),
        &[
            Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::HASTE,
            },
        ],
    )],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
