const BOTH: StatValue = StatValue::AtLeast {
    value: &StatValue::Sum(&[
        StatValue::AtLeast {
            value: &StatValue::Count(CountFilter::in_your_graveyard(INSTANT_KIND)),
            minimum: 1,
        },
        StatValue::AtLeast {
            value: &StatValue::Count(CountFilter::in_your_graveyard(SORCERY_KIND)),
            minimum: 1,
        },
    ]),
    minimum: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE)).when(BOTH),
        )],
    }],
    ..CardRules::EMPTY
};
