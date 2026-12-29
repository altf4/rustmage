const VIGILANCE: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::VIGILANCE,
};

const OPTIONAL: TargetSpec = TargetSpec::up_to(
    1,
    TargetRule::Grouped {
        base: &TargetRule::CREATURE,
        constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
    },
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::CREATURE), OPTIONAL, OPTIONAL]),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::SelectGroup(2),
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::SelectGroup(0),
            VIGILANCE,
            Instruction::SelectGroup(1),
            VIGILANCE,
            Instruction::SelectGroup(2),
            VIGILANCE,
        ],
    ),
    ..CardRules::EMPTY
};
