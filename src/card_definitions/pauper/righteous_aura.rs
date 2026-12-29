pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 2,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        &[Instruction::PreventNextSourceDamageToController { color: None }],
    )],
    ..CardRules::EMPTY
};
