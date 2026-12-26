pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        opening_hand_battlefield: true,
        cast_timing_grants: &[CastFilter::Any],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(0, CastFilter::Any)],
    }],
    ..CardRules::EMPTY
};
