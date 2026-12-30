pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        adventure_identity: Some("Gollum, Silent Slinker // Meager Meal"),
        adventure_spell: Some(Card(5183)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
