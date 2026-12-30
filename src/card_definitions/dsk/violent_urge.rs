pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DOUBLE_STRIKE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
