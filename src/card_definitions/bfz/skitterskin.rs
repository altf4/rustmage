pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::OtherControlledColorlessCreatures, 1),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
            &[Instruction::Regenerate(Subject::Source)],
        )
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
