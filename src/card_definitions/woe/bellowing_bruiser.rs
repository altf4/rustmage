pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        adventure_identity: Some("Bellowing Bruiser // Beat a Path"),
        adventure_spell: Some(Card(5213)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
