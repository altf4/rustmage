pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CardsDiscardedThisTurn, 1),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::mana_and_tap(generic(1))
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
