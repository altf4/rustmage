pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
        ],
    ),
    ..CardRules::EMPTY
};
