pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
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
                    value: &StatValue::Tokens(CountFilter::controlled(0)),
                    minimum: 1,
                },
                2,
                0,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::TRAMPLE).when(
                StatValue::AtLeast {
                    value: &StatValue::Tokens(CountFilter::controlled(0)),
                    minimum: 1,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
