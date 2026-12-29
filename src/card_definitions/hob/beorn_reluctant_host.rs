pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        adventure_identity: Some("Beorn, Reluctant Host // Till and Tend"),
        adventure_spell: Some(Card(5191)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
