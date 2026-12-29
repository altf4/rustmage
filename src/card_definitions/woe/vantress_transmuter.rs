pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    extras: &CardExtras {
        adventure_identity: Some("Vantress Transmuter // Croaking Curse"),
        adventure_spell: Some(Card(5204)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
