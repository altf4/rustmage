const EQUIPMENT: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Equipment"),
    ..CountFilter::controlled(ARTIFACT_KIND)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::OTHER_YOURS],
            value: StatValue::AtLeast {
                value: &EQUIPMENT,
                minimum: 1,
            },
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};
