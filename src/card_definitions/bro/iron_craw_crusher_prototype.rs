pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6793)),
        ..CardExtras::EMPTY
    },
    ..super::card_6793::RULES
};
