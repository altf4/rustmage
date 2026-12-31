const LONE_CREATURE: StatValue = StatValue::Exactly {
    value: &StatValue::CONTROLLER_CREATURES,
    expected: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::matching(
                    CreatureFilter::YOURS,
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )
                .when(LONE_CREATURE),
            ),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter::YOURS],
                value: LONE_CREATURE,
                stats: Stats {
                    power: 2,
                    toughness: 0,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
