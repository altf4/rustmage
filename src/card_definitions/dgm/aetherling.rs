pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
            &[Instruction::BlinkSourceUntilEndStep],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::CANT_BE_BLOCKED,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::grow(Subject::Source, 1, -1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::grow(Subject::Source, -1, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
