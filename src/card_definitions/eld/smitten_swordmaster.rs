pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        adventure_identity: Some("Smitten Swordmaster // Curry Favor"),
        adventure_spell: Some(Card(10466)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
