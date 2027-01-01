pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::White]),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
