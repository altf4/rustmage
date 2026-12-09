pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        prototype_parent: Some(Card(6693)),
        ..CardExtras::EMPTY
    },
    ..super::card_6693::RULES
};
