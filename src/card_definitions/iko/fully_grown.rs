pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 3,
                toughness: 3,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Trample,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
