pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Flying,
                amount: 1,
            },
            Instruction::Scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
