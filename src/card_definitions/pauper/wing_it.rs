pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::put_counters(Subject::Targets, CounterKind::Flying, 1),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
