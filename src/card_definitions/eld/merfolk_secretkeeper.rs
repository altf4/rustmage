pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        adventure_identity: Some("Merfolk Secretkeeper // Venture Deeper"),
        adventure_spell: Some(Card::from_catalogue_id(10412)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
