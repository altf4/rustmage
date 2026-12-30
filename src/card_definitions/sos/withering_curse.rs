pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::GainedLife,
                skip: 2,
            },
            Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Destroy),
            Instruction::Skip(1),
            Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2),
        ],
    ),
    ..CardRules::EMPTY
};
