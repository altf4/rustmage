pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
        Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::INDESTRUCTIBLE,
        },
    ])],
    ..CardRules::EMPTY
};
