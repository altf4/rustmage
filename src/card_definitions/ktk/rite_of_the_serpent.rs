pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            // Snapshot the counter condition before the destroy attempt, even if it regenerates.
            Instruction::IfSubjectHasCounter {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::create_tokens(Card::from_catalogue_id(19315), 1),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
