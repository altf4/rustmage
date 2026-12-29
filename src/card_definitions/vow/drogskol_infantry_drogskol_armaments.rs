pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
