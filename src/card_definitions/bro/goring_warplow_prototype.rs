pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6774)),
        ..CardExtras::EMPTY
    },
    ..super::card_6774::RULES
};
