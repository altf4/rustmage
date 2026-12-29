pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Obyra's Attendants // Desperate Parry"),
        adventure_spell: Some(Card(5193)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
