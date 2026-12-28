pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::damage(1),
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
