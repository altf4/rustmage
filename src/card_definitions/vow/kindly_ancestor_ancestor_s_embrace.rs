pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
