pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Black]))
                    .with_self_sacrifice(),
                &[Instruction::Discover(AmountValue::Fixed(4))],
            )
        },
    ],
    ..CardRules::EMPTY
};
