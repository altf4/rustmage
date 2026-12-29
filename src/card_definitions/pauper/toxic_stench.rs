pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(4),
        }),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::DESTROY_WITHOUT_REGENERATION,
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    ),
    ..CardRules::EMPTY
};
