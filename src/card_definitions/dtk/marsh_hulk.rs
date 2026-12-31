pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),

    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(6, &[ChoiceColor::Black]),
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
