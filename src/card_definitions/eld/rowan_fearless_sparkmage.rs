pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 3, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[
                Instruction::DamageAllTargetsScaled(AmountValue::Fixed(1)),
                Instruction::prevent_blocking(Subject::Targets),
            ],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::TakeCreaturesUntilEndTurn],
        ),
    ],
    ..CardRules::EMPTY
};
