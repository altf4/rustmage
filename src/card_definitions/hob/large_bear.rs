pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::REACH
        .union(Keywords::HASTE)
        .union(Keywords::TRAMPLE),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
