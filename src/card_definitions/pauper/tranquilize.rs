pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::Tap,
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 3),
        ],
    ),
    ..CardRules::EMPTY
};
