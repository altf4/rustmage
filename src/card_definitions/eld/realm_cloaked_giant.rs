pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        adventure_identity: Some("Realm-Cloaked Giant // Cast Off"),
        adventure_spell: Some(Card::from_catalogue_id(10381)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
