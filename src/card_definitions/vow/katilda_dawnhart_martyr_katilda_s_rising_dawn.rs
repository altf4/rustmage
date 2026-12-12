const POPULATION: StatValue = StatValue::CountUnion(&[
    CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Spirit"),
        basic: false,
        other: false,
        cards_only: false,
    },
    CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 32,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    },
]);
const EXPR: StatExpr = StatExpr {
    value: POPULATION,
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(EXPR),
    toughness: Some(EXPR),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Vampire")],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Cda,
            fragments: &[StaticAbilityFragment::DynamicStats(0, STATS)],
        },
    ],
    extras: &CardExtras {
        dynamic_stats: Some(STATS),
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 3,
            colored: [2, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
