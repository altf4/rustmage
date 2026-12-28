pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_creatures(CreatureSet::YOURS, 2, 0),
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::UntapCreatures(CreatureFilter::YOURS),
        ],
    ),
    ..CardRules::EMPTY
};
