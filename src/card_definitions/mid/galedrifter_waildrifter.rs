pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
