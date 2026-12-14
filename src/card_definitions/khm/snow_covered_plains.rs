pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    deck_limit: None,
    extras: &CardExtras {
        snow: true,
        has_rules_abilities: Some(true),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
