const CREATURE_COUNT: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 1,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    }),
    multiplier: 1,
    offset: 0,
};
const SIZE: DynamicStats = DynamicStats {
    power: Some(CREATURE_COUNT),
    toughness: Some(CREATURE_COUNT),
};
const SOLDIER: ReplacementSpec = ReplacementSpec::AddCreatureToken(Card(5318));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Cda,
            fragments: &[StaticAbilityFragment::DynamicStats(0, SIZE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, SOLDIER)],
        },
    ],
    extras: &CardExtras {
        dynamic_stats: Some(SIZE),
        replacement_effects: &[SOLDIER],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
