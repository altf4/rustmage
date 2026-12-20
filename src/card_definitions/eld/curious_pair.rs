pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        adventure_identity: Some("Curious Pair // Treats to Share"),
        adventure_spell: Some(Card::from_catalogue_id(10513)),
        has_rules_abilities: Some(false),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
