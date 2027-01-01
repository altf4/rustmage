pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SkipExtraTurns],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfForExtraTurn),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
