// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 7),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
