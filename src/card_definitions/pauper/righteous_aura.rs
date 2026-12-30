pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 2,
            ..ActivationCost::mana(ManaCost::WHITE)
        },
        &[Instruction::PreventNextSourceDamageToController { color: None }],
    )],
    ..CardRules::EMPTY
};
