pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
