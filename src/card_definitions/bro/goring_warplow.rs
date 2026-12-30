pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::DEATHTOUCH,
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6957)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
