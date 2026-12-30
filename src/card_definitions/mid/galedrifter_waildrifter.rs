pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
        ..CardExtras::TRANSFORMING
    },
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
