// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(1)),
        ]),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::GreatestCreaturePower,
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 3,
            },
            Instruction::MayIfTargetGroupsPresent {
                groups: &[1],
                skip: 2,
            },
            Instruction::SelectGroup(1),
            Instruction::ReturnToHand,
        ],
    ),

    ..CardRules::EMPTY
};
