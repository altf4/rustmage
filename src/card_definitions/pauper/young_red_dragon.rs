pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    extras: &CardExtras {
        adventure_identity: Some("Young Red Dragon // Bathe in Gold"),
        adventure_spell: Some(Card(16563)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
