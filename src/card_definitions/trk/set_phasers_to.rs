// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Stun",
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::Tap,
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        SpellMode {
            text: "Kill",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[Instruction::damage(3)],
        },
    ]),
    ..CardRules::EMPTY
};
