pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Tap,
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 3),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
