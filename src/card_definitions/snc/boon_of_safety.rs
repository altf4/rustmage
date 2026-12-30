pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::Shield, 1),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
