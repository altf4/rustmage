pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 3,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Reach,
                amount: 1,
            },
            Instruction::Untap,
        ],
    ),
    ..CardRules::EMPTY
};
