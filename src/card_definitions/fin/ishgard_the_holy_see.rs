// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[],
    activated: &[ActivatedAbility::TAP_WHITE],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Always,
    keywords: Keywords::NONE,
    extras: &CardExtras {
        adventure_identity: Some("Ishgard, the Holy See // Faith & Grief"),
        adventure_spell: Some(Card(5196)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
