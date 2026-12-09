pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card::from_catalogue_id(6860)),
        ..CardExtras::EMPTY
    },
    ..super::card_6860::RULES
};
