pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Green],
            ),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
