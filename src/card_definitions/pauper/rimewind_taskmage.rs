pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControlledSnow(0), 4),
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::PERMANENT),
            &[Instruction::may(1), Instruction::TapOrUntap],
        )
    }],
    ..CardRules::EMPTY
};
