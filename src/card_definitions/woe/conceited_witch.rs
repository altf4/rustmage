pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        adventure_identity: Some("Conceited Witch // Price of Beauty"),
        adventure_spell: Some(Card(5188)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
