pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    extras: &CardExtras {
        adventure_identity: Some("Beluna's Gatekeeper // Entry Denied"),
        adventure_spell: Some(Card(5200)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
