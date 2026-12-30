// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::DoubleCounterKind {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
            },
        ],
    ),
    ..CardRules::EMPTY
};
