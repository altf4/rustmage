pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 2, 1),
            Instruction::IfTargetLegendary { group: 0, skip: 1 },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::LIFELINK,
            },
        ],
    ),
    ..CardRules::EMPTY
};
