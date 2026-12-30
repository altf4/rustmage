pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
