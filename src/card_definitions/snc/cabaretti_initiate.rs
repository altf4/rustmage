pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::White])],
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
