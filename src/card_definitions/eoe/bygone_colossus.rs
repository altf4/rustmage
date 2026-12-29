pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    extras: &CardExtras {
        warp_cost: Some(generic(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
