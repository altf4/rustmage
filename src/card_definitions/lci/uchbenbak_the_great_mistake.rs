pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
            8,
        ),
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::Blue, ChoiceColor::Black],
            )),
            &[Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
