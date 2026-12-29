pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            guard: ActivationGuard::OpponentWasDealtLegendaryCombatDamageThisTurn,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    sacrifice: true,
                    ..ActivationCost::TAP
                },
                &[Instruction::draw(2)],
            )
        },
    ],
    ..CardRules::EMPTY
};
