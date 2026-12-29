pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CardsDiscardedThisTurn, 1),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                life: 1,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
