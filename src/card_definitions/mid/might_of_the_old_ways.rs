pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::DistinctControlledCreaturePowers, 3),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
