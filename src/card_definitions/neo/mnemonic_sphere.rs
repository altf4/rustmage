pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
                .with_self_sacrifice(),
            &[Instruction::draw(2)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::BLUE)
                },
                &[Instruction::draw(1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
