pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                },
            ),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                },
            ),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            Instruction::TargetStatsUntilNextTurn {
                power: -3,
                toughness: 0,
            },
            Instruction::SelectGroup(1),
            Instruction::TargetStatsUntilNextTurn {
                power: -2,
                toughness: 0,
            },
            Instruction::SelectGroup(2),
            Instruction::TargetStatsUntilNextTurn {
                power: -1,
                toughness: 0,
            },
        ],
    }],

    ..CardRules::EMPTY
};
