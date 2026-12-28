pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::White)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
