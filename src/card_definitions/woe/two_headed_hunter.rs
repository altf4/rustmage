pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        adventure_identity: Some("Two-Headed Hunter // Twice the Rage"),
        adventure_spell: Some(Card(5185)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
