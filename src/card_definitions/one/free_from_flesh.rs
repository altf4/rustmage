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
                kind: CounterKind::Oil,
                amount: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
