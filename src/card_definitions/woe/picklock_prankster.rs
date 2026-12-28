pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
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
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        adventure_identity: Some("Picklock Prankster // Free the Fae"),
        adventure_spell: Some(Card(5189)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
