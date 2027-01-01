pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfSubjectHasCounter {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                skip: 2,
            },
            Instruction::damage(5),
            Instruction::Skip(1),
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
