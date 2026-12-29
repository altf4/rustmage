pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
