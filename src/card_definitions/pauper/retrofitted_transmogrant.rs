pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            &[Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL
                    .tapped()
                    .with_counter(CounterKind::PlusOne, 2),
            )],
        )
    }],
    ..CardRules::EMPTY
};
