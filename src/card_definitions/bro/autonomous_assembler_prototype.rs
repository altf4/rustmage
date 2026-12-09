pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        prototype_parent: Some(Card(6704)),
        ..CardExtras::EMPTY
    },
    ..super::card_6704::RULES
};
