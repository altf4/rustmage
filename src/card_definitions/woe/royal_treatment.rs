pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::CreateRole {
                token: Card(5319),
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
