pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::MayPayMana {
            cost: generic(1),
            skip: 1,
        },
        Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::INDESTRUCTIBLE,
        },
    ])],
    ..CardRules::EMPTY
};
