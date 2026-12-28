pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -3,
                toughness: 0,
            },
            Instruction::SelectGroup(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 0,
                toughness: -3,
            },
        ],
    ),
    ..CardRules::EMPTY
};
