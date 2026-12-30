pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            // A spell on the stack cannot establish the battlefield-source duration.
            Instruction::PhaseOutTargetWhileSourceControlled,
        ],
    ),
    ..CardRules::EMPTY
};
