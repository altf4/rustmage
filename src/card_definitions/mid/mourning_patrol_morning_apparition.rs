pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::TRANSFORMING
    },
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
