pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::GREEN),
            &[Instruction::AttackWithoutDefenderThisTurn],
        )
    }],
    ..CardRules::EMPTY
};
