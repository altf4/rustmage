pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            2,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
