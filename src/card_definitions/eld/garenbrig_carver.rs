pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        adventure_identity: Some("Garenbrig Carver // Shield's Might"),
        adventure_spell: Some(Card::from_catalogue_id(10521)),
        has_rules_abilities: Some(false),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
