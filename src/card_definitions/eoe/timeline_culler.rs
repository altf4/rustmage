pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        warp: Some(&WarpSpec {
            life: 2,
            from_graveyard: true,
            ..WarpSpec::fixed(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
