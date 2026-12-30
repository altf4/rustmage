pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MUTATE.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Green, ChoiceColor::Green],
                ),
                ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Green, ChoiceColor::Green],
                ),
            ],
            from_graveyard: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
