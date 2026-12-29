pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        adventure_identity: Some("Picklock Prankster // Free the Fae"),
        adventure_spell: Some(Card(5189)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
