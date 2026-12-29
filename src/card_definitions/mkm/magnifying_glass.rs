pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::create_tokens(Card(5296), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
