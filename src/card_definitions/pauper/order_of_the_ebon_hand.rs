pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_WHITE,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 2])),
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
