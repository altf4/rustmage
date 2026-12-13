pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Creature,
                    constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                },
                min: 0,
                max: 1,
            },
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Creature,
                    constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
                },
                min: 0,
                max: 1,
            },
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
