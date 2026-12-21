pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    extras: &CardExtras {
        adventure_identity: Some("Foulmire Knight // Profane Insight"),
        adventure_spell: Some(Card(10447)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
