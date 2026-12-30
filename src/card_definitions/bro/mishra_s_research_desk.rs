pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            &[Instruction::ExileTopChoosePlay {
                amount: AmountValue::Fixed(2),
                next_turn: true,
            }],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
    ],
    ..CardRules::EMPTY
};
