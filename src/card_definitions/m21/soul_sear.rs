pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::damage(5),
            Instruction::RemoveKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
