pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2])),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            3,
        )],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
