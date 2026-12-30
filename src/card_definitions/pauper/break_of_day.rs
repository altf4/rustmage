pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
            Instruction::If {
                guard: StepGuard::at_most(StatValue::ControllerLife, 5),
                skip: 1,
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::INDESTRUCTIBLE),
        ],
    ),
    ..CardRules::EMPTY
};
