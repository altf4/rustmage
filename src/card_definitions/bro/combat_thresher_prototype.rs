pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        prototype_parent: Some(Card(6726)),
        ..CardExtras::EMPTY
    },
    ..super::card_6726::RULES
};
