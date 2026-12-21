pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Faerie Guidemother // Gift of the Fae"),
        adventure_spell: Some(Card::from_catalogue_id(10365)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
