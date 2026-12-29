const POPULATION: StatValue = StatValue::CountUnion(&[
    CountFilter {
        subtype: Some("Spirit"),
        ..CountFilter::controlled(0)
    },
    CountFilter::controlled(ENCHANTMENT_KIND),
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
            fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 3,
            colored: [2, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
