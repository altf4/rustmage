pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 1, 4),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::REACH,
            },
        ],
    ),
    ..CardRules::EMPTY
};
