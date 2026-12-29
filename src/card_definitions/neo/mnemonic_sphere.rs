pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(2)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
                },
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
