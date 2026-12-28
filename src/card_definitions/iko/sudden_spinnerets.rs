pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 1, 3),
            Instruction::put_counters(Subject::Targets, CounterKind::Reach, 1),
            Instruction::Untap,
        ],
    ),
    ..CardRules::EMPTY
};
