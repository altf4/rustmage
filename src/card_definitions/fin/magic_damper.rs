pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
