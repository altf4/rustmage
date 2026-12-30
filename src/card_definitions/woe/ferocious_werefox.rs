pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        adventure_identity: Some("Ferocious Werefox // Guard Change"),
        adventure_spell: Some(Card(5222)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
