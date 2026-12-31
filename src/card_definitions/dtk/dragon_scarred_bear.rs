pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
            &[Instruction::Regenerate(Subject::Source)],
        )
    }],
    ..CardRules::EMPTY
};
