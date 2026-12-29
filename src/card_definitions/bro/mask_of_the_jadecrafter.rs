pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::ZERO)
                },
                &[
                    Instruction::ActivationX,
                    Instruction::CreateSizedToken {
                        token: Card::from_catalogue_id(6971),
                        size: AmountValue::ChosenX,
                    },
                ],
            )
        },
        ActivatedAbility::unearth(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
    ],
    ..CardRules::EMPTY
};
