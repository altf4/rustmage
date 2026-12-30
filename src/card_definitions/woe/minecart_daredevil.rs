pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    extras: &CardExtras {
        adventure_identity: Some("Minecart Daredevil // Ride the Rails"),
        adventure_spell: Some(Card(5215)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
