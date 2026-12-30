pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::put_counters(Subject::Targets, CounterKind::Trample, 1),
        ],
    ),
    ..CardRules::EMPTY
};
