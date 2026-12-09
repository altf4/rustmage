pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6874)),
        ..CardExtras::EMPTY
    },
    ..super::card_6874::RULES
};
