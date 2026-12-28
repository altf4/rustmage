pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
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
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Obyra's Attendants // Desperate Parry"),
        adventure_spell: Some(Card(5193)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
