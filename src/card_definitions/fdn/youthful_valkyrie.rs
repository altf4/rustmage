pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Angel"])),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
