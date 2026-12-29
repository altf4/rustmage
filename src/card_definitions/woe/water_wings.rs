pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(4),
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING.union(Keywords::HEXPROOF),
            },
        ],
    ),
    ..CardRules::EMPTY
};
