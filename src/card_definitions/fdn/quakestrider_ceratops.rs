pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(12, 8),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
