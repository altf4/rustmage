pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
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
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        adventure_identity: Some("Bofur, Reliable Guardian // Concerted Care"),
        adventure_spell: Some(Card(5205)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
