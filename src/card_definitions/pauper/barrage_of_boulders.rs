pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_group(
                &[BattlefieldFilter::OPPOSING_CREATURE],
                AmountValue::Fixed(1),
            ),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Each),
        ],
    ),
    ..CardRules::EMPTY
};
