const BLESSED: StepGuard = StepGuard::at_least(StatValue::HasCitysBlessing, 1);
const NOT_BLESSED: StepGuard = StepGuard::at_most(StatValue::HasCitysBlessing, 0);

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
