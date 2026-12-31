pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    1,
                ),
                skip: 2,
            },
            Instruction::PreventCombatDamageFromCreaturesControlledByThisTurn(PlayerSet::Opponent),
            Instruction::Skip(1),
            Instruction::PreventCombatDamageFromPowerAtMostThisTurn(i128::MAX),
        ],
    ),
    ..CardRules::EMPTY
};
