const ALTERNATIVES: &[ManaCost] = &[
    ManaCost::with_symbols(
        0,
        &[
            ChoiceColor::White,
            ChoiceColor::White,
            ChoiceColor::White,
            ChoiceColor::Red,
        ],
    ),
    ManaCost::with_symbols(
        0,
        &[
            ChoiceColor::White,
            ChoiceColor::White,
            ChoiceColor::Red,
            ChoiceColor::Red,
        ],
    ),
    ManaCost::with_symbols(
        0,
        &[
            ChoiceColor::White,
            ChoiceColor::Red,
            ChoiceColor::Red,
            ChoiceColor::Red,
        ],
    ),
    ManaCost::with_symbols(0, &[ChoiceColor::Red; 4]),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DOUBLE_STRIKE,
    extras: &CardExtras {
        cost_alternatives: ALTERNATIVES,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: ALTERNATIVES,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 4]))
        },
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};
