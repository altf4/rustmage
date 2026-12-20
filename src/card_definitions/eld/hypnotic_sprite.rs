pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Hypnotic Sprite // Mesmeric Glare"),
        adventure_spell: Some(Card::from_catalogue_id(10407)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
