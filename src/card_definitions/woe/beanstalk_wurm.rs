pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::REACH,
    extras: &CardExtras {
        adventure_identity: Some("Beanstalk Wurm // Plant Beans"),
        adventure_spell: Some(Card(5207)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
