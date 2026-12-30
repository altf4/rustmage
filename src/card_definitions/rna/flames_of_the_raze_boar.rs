// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::damage(4),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    1,
                ),
                skip: 1,
            },
            Instruction::DamageOtherCreaturesOfTargetController {
                group: 0,
                amount: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
