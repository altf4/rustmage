pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerIncarnation(&TriggerCondition::SURVIVAL),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Flying,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
