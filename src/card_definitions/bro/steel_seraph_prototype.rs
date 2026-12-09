pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card(6884)),
        ..CardExtras::EMPTY
    },
    ..super::card_6884::RULES
};
