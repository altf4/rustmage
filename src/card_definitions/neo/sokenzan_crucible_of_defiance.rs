pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red]))
                },
                &[
                    Instruction::CreateTokensScaledRememberEntrants {
                        token: Card::from_catalogue_id(7492),
                        amount: AmountValue::Fixed(2),
                        tapped: false,
                    },
                    Instruction::GrantRememberedCreatures(Keywords::HASTE),
                ],
            )
        },
    ],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            1,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
