pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
