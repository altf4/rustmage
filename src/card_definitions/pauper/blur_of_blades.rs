pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
            Instruction::DamageTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
