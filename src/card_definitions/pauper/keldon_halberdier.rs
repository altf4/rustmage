pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
