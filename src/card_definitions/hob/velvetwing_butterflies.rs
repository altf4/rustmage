pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Velvetwing Butterflies // Gaze in Wonder"),
        adventure_spell: Some(Card(5203)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
