const OPTIONAL: TargetSpec = TargetSpec {
    rule: TargetRule::Grouped {
        base: &TargetRule::Creature,
        constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
    },
    min: 0,
    max: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::Creature), OPTIONAL, OPTIONAL]),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
            Instruction::SelectGroup(1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
            Instruction::SelectGroup(2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
            Instruction::GrowTargetGroup {
                group: 0,
                power: 3,
                toughness: 3,
            },
            Instruction::GrowTargetGroup {
                group: 1,
                power: 2,
                toughness: 2,
            },
            Instruction::GrowTargetGroup {
                group: 2,
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
