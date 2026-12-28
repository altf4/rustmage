const DYNAMIC: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: -1,
            kind: 0,
            exclude: 0,
            subtype: Some("Rat"),
            basic: false,
            other: true,
            cards_only: false,
        }),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, DYNAMIC)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(DYNAMIC),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
