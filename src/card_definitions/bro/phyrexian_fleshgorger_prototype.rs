pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6841)),
        ..CardExtras::EMPTY
    },
    ..super::card_6841::RULES
};
