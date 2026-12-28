pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Tap,
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
