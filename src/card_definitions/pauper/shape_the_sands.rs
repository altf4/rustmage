pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 0, 5),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::REACH,
            },
        ],
    ),
    ..CardRules::EMPTY
};
