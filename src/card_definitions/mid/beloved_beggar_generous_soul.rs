pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::White; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
