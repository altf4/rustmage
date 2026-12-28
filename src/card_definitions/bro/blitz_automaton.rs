pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6959)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
