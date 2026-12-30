pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::INDESTRUCTIBLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
