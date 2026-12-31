pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(3, &[ChoiceColor::Blue]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
