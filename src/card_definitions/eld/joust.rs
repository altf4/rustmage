pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Knight",
                skip: 1,
            },
            Instruction::grow(Subject::Targets, 2, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
