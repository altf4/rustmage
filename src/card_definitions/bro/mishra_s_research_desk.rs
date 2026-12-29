pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::ExileTopChoosePlay {
                amount: AmountValue::Fixed(2),
                next_turn: true,
            }],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
    ],
    ..CardRules::EMPTY
};
