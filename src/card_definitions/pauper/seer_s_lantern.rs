pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::scry(1)],
        ),
    ],
    ..CardRules::EMPTY
};
