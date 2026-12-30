// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::InstantSorcerySpellsCastThisTurn, 1),
            ..ActivatedAbility::tap(&[Instruction::gain_life(2)])
        },
    ],
    ..CardRules::EMPTY
};
