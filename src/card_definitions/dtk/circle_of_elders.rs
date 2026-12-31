pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
        ..ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::colorless(3))])
    }],
    ..CardRules::EMPTY
};
