// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
