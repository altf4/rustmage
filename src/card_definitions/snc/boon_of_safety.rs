pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Shield,
                amount: 1,
            },
            Instruction::Scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
