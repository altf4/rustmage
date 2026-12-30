// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
        ]),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    1,
                ),
                skip: 3,
            },
            Instruction::may_if(OptionalCondition::TargetGroupsPresent(&[1]), 2),
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),

    ..CardRules::EMPTY
};
