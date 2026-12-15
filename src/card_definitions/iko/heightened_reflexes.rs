pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 0,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::FirstStrike,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
