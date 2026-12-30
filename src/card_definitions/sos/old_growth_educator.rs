pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::If {
            guard: StepGuard::GainedLife,
            skip: 1,
        },
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
    ])],
    keywords: Keywords::REACH.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
