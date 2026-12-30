pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::damage(4),
            Instruction::SelectGroup(1),
            Instruction::CreateRole {
                token: Card(5275),
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
