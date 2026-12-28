pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Fang Dragon // Forktail Sweep"),
        adventure_spell: Some(Card(16538)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
