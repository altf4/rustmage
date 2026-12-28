pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::Shield, 1),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
