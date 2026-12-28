const BOTH: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::NamedCount {
            filter: CountFilter {
                zone: CountZone::Battlefield,
                relation: -1,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            },
            name: "Plague Rats",
        },
        multiplier: 1,
        offset: 0,
    }),
    toughness: Some(StatExpr {
        value: StatValue::NamedCount {
            filter: CountFilter {
                zone: CountZone::Battlefield,
                relation: -1,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            },
            name: "Plague Rats",
        },
        multiplier: 1,
        offset: 0,
    }),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, BOTH)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(BOTH),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
