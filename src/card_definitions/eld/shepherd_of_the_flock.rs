pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        adventure_identity: Some("Shepherd of the Flock // Usher to Safety"),
        adventure_spell: Some(Card::from_catalogue_id(10384)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
