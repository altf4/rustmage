pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            // A spell on the stack cannot establish the battlefield-source duration.
            Instruction::PhaseOutTargetWhileSourceControlled,
        ],
    ),
    ..CardRules::EMPTY
};
