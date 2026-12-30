pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
