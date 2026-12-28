pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        cast_timing_grants: &[CastFilter::Subtype("Sliver")],
        cast_timing_grants_all_players: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
