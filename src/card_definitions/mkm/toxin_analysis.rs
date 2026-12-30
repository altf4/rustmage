pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
            },
            Instruction::investigate(Card(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
