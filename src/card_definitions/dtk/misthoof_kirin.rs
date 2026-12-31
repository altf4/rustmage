pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::White]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    ..CardRules::EMPTY
};
