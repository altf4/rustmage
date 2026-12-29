// One chosen X pays both printed X symbols.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::ZERO)
                },
                &[
                    Instruction::ActivationX,
                    Instruction::ActivationX,
                    Instruction::Draw(PlayerSet::Controller, AmountValue::ChosenX),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[
                        ChoiceColor::Red,
                        ChoiceColor::Red,
                        ChoiceColor::Green,
                        ChoiceColor::Green,
                    ],
                )),
                &[Instruction::TransformSource],
            )
        },
    ],
    ..CardRules::EMPTY
};
