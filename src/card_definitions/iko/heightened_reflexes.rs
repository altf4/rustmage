pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::put_counters(Subject::Targets, CounterKind::FirstStrike, 1),
        ],
    ),
    ..CardRules::EMPTY
};
