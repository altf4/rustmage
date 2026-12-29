pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        adventure_identity: Some("Bofur, Reliable Guardian // Concerted Care"),
        adventure_spell: Some(Card(5205)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
