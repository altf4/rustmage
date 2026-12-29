// Direct typed back face from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::NoncombatDamageDealtByColorThisTurn(ChoiceColor::Red),
                4,
            ),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
                &[Instruction::TransformSource],
            )
        },
    ],
    ..CardRules::EMPTY
};
