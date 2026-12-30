pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Threadbind Clique // Rip the Seams"),
        adventure_spell: Some(Card(5211)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
