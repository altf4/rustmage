pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 2])),
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
