pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        adventure_identity: Some("Lonesome Unicorn // Rider in Need"),
        adventure_spell: Some(Card::from_catalogue_id(10375)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
