pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6729)),
        ..CardExtras::EMPTY
    },
    ..super::card_6729::RULES
};
