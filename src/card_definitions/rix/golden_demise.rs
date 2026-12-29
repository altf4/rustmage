const BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: Some(1),
    maximum: None,
};
const NOT_BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: None,
    maximum: Some(0),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: NOT_BLESSED,
                skip: 1,
            },
            Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2),
            Instruction::If {
                guard: BLESSED,
                skip: 1,
            },
            Instruction::grow_group(BattlefieldGroup::OPPOSING_CREATURES, -2, -2),
        ],
    ),
    ..CardRules::EMPTY
};
