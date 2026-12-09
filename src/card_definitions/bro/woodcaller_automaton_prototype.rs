pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card(6944)),
        ..CardExtras::EMPTY
    },
    ..super::card_6944::RULES
};
