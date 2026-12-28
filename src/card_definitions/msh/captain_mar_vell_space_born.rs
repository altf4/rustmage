// Complete printed body and conditional as-though permission, using actual cast history.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Any)],
    }],
    extras: &CardExtras {
        cast_timing_requires_opponent_spell: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
