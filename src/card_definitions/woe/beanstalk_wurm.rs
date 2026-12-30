pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        adventure_identity: Some("Beanstalk Wurm // Plant Beans"),
        adventure_spell: Some(Card(5207)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
