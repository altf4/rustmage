pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                    minimum: 4,
                },
                1,
                1,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::LIFELINK).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                    minimum: 4,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
