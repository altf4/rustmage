const DESERT: StatValue = StatValue::Sum(&[
    StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Desert"),
        basic: false,
        other: false,
        cards_only: false,
    }),
    StatValue::Count(CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some("Desert"),
        basic: false,
        other: false,
        cards_only: true,
    }),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: DESERT,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
