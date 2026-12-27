pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Red)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
