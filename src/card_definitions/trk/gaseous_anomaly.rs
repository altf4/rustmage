// Pinned XMage: the second activation pays mana, taps and sacrifices before
// drawing and creating the tapped New Planet token.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(5, &[ChoiceColor::Blue]))
                .with_self_sacrifice(),
            &[
                Instruction::draw(2),
                Instruction::create_tapped_tokens(Card(6009), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
