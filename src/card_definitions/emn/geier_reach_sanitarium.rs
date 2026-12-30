pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[
                Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1)),
                Instruction::discard_from(PlayerSet::Each, AmountValue::Fixed(1)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
