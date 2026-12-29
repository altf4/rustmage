pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Smaug, the Great Calamity // Spew Flame"),
        adventure_spell: Some(Card(5221)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
