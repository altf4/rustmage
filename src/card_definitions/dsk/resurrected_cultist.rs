pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2])),
            &[Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
