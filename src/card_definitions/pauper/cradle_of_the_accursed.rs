pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(3)).with_self_sacrifice(),
                &[Instruction::create_tokens(Card(5258), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
