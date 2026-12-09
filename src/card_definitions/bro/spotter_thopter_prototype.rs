pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card(6881)),
        ..CardExtras::EMPTY
    },
    ..super::card_6881::RULES
};
