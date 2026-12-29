// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
