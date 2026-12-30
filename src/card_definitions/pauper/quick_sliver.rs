pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Subtype(
            "Sliver",
        ))],
    }],
    extras: &CardExtras {
        cast_timing_grants_all_players: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
