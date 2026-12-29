pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::DistinctControlledCreaturePowers, 3),
                skip: 2,
            },
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 1),
            Instruction::Skip(1),
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
        ],
    ),
    ..CardRules::EMPTY
};
