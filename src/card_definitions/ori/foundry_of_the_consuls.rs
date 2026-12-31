pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
            &[Instruction::create_tokens(Card(5266), 2)],
        ),
    ],
    ..CardRules::EMPTY
};
