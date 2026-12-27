pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(2)),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 2,
            },
        ]),
        &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::CANT_BLOCK,
            },
        ],
    ),
    ..CardRules::EMPTY
};
