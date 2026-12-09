pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6861)),
        ..CardExtras::EMPTY
    },
    ..super::card_6861::RULES
};
