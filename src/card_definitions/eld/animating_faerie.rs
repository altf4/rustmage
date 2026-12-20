pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Animating Faerie // Bring to Life"),
        adventure_spell: Some(Card::from_catalogue_id(10395)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
