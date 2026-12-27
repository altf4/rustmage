pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        phyrexian_spell_symbols: &[
            PhyrexianSymbol::Mono(ChoiceColor::Green),
            PhyrexianSymbol::Mono(ChoiceColor::Green),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
