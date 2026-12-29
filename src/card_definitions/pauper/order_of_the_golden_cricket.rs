pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(0, &[ChoiceColor::White]),
            skip: 1,
        },
        Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        },
    ])],
    ..CardRules::EMPTY
};
