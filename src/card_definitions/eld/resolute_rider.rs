const LIFELINK: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]))
    },
    &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::LIFELINK,
    }],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::White,
                    ChoiceColor::Black,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 4]),
        ],
        ..CardExtras::EMPTY
    },
    activated: &[
        LIFELINK,
        ActivatedAbility {
            cost: ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Black],
                    ),
                    ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
                    ),
                    ManaCost::with_symbols(0, &[ChoiceColor::White; 3]),
                ],
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 3]))
            },
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..LIFELINK
        },
    ],
    ..CardRules::EMPTY
};
