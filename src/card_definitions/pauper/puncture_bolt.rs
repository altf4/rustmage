pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(1),
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
