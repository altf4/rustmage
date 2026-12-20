pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    extras: &CardExtras {
        adventure_identity: Some("Rimrock Knight // Boulder Rush"),
        adventure_spell: Some(Card(10500)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
