const DYNAMIC: DynamicStats = DynamicStats {
    power: None,
    toughness: Some(StatExpr {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: -1,
            kind: 2,
            exclude: 0,
            subtype: Some("Forest"),
            basic: false,
            other: false,
            cards_only: false,
        }),
        multiplier: 1,
        offset: 0,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, DYNAMIC)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(DYNAMIC),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
