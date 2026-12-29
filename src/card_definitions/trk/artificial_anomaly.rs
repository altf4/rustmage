// Pinned Oracle and XMage: colorless mana or paid sacrifice for life swing and Planet.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            },
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
                Instruction::create_tapped_tokens(Card(6009), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
