pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    extras: &CardExtras {
        prototype_parent: Some(Card(6733)),
        ..CardExtras::EMPTY
    },
    ..super::card_6733::RULES
};
