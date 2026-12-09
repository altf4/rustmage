pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6713)),
        ..CardExtras::EMPTY
    },
    ..super::card_6713::RULES
};
