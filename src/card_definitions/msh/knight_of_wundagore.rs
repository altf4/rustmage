// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::OtherCreatureCounterPlacedByYou {
            kind: CounterKind::PlusOne,
        }),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
