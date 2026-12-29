pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_pay(&[ResolutionCost::mana(ManaCost::WHITE)], 1),
        Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        },
    ])],
    ..CardRules::EMPTY
};
