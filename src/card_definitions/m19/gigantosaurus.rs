pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
