pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
            &[
                Instruction::grow(Subject::Source, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::HASTE,
                },
            ],
        )
    }],

    ..CardRules::EMPTY
};
