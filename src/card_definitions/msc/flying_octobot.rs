pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::other_enters_you(
            EntryPredicate::subtypes(&["Villain"]),
        )),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
