pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            },
            Instruction::scry(1),
        ],
    ),

    ..CardRules::EMPTY
};
