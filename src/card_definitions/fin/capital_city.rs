pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};
