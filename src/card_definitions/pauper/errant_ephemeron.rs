pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
