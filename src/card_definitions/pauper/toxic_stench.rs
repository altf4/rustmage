pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(colors::BLACK),
        }),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 2,
            },
            Instruction::DESTROY_WITHOUT_REGENERATION,
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    ),
    ..CardRules::EMPTY
};
