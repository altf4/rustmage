// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[],
    activated: &[ActivatedAbility::tap_for_colors::<20>()],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::UnlessPlaneswalker,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
