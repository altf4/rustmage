pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PERMANENT),
                TargetSpec::one(TargetRule::Grouped {
                    base: &TargetRule::PERMANENT,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                }),
            ]),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::SelectGroup(1),
                Instruction::Untap(Subject::Targets),
            ],
        ),
        ActivatedAbility::loyalty(-2, one(TargetRule::Any), &[Instruction::damage(3)]),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::FlipCoinsExtraTurns { coins: 5 }],
        ),
    ],
    ..CardRules::EMPTY
};
