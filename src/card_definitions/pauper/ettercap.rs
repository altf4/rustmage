pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        adventure_identity: Some("Ettercap // Web Shot"),
        adventure_spell: Some(Card(16536)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
