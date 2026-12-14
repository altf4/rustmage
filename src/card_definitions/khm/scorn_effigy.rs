pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::ZERO),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
