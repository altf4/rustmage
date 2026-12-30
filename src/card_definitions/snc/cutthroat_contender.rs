// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::ZERO
            },
            &[Instruction::grow(Subject::Source, 1, 0)],
        )
    }],
    ..CardRules::EMPTY
};
