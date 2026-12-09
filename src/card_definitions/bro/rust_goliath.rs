pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6966)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
