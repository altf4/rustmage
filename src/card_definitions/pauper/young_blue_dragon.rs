pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Young Blue Dragon // Sand Augury"),
        adventure_spell: Some(Card(16561)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
