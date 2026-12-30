// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 3,
            ..ActivationCost::TAP
        },
        &[
            Instruction::IfCoinFlipWon { skip: 1 },
            Instruction::gain_life(6),
        ],
    )],
    ..CardRules::EMPTY
};
