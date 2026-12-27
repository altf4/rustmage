pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 0,
                toughness: 5,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::REACH,
            },
        ],
    ),
    ..CardRules::EMPTY
};
