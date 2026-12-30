pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
