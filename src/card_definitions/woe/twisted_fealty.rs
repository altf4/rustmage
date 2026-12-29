pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::SelectGroup(1),
            Instruction::CreateRole {
                token: Card(5248),
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
