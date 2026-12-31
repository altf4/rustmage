pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(5, &[ChoiceColor::Blue]))
                .with_self_sacrifice(),
            &[Instruction::draw(2)],
        ),
    ],
    ..CardRules::EMPTY
};
