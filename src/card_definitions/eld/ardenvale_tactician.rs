pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Ardenvale Tactician // Dizzying Swoop"),
        adventure_spell: Some(Card::from_catalogue_id(10359)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
