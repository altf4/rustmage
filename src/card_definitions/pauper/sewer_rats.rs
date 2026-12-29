pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        },
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        activation_turn_limits: &[(0, 3)],

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
