pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
