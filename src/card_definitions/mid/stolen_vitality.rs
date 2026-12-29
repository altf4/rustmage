pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 1),
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::ControllerTurn),
                minimum: 1,
                skip: 2,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::Skip(1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
