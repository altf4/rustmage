pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        adventure_identity: Some("Besotted Knight // Betroth the Beast"),
        adventure_spell: Some(Card(5212)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
