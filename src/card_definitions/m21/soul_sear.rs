pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::Damage(5),
            Instruction::RemoveKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
