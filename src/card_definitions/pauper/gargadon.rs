pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
