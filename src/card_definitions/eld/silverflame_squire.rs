pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        adventure_identity: Some("Silverflame Squire // On Alert"),
        adventure_spell: Some(Card::from_catalogue_id(10388)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
