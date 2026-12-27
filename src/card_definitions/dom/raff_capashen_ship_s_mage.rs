// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(0, CastFilter::Historic)],
    }],
    extras: &CardExtras {
        cast_timing_grants: &[CastFilter::Historic],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
