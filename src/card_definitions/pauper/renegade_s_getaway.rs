pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5487), 1),
        ],
    ),
    ..CardRules::EMPTY
};
