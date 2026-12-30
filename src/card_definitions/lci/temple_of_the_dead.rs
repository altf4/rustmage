pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::AnyPlayerHandSizeAtMost(1), 1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
                &[Instruction::TransformSource],
            )
        },
    ],
    ..CardRules::EMPTY
};
