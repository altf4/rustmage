pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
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
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        adventure_identity: Some("Ferocious Werefox // Guard Change"),
        adventure_spell: Some(Card(5222)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
