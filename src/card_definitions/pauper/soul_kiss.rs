pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        },
        &[Instruction::grow(Subject::Attached, 2, 2)],
    )],
    extras: &CardExtras {
        activation_turn_limits: &[(0, 3)],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
