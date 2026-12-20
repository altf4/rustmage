pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    extras: &CardExtras {
        adventure_identity: Some("Order of Midnight // Alter Fate"),
        adventure_spell: Some(Card(10458)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
