pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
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
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                    StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                        minimum: 4,
                    },
                    2,
                    2,
                )),
                StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::TRAMPLE).when(
                    StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                        minimum: 4,
                    },
                )),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                    StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                        minimum: 8,
                    },
                    2,
                    2,
                )),
                StaticAbilityFragment::StaticRuleGrant(
                    KeywordGrant::source(Keywords::MAX_ONE_BLOCKER).when(StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                        minimum: 8,
                    }),
                ),
            ],
        },
    ],
    ..CardRules::EMPTY
};
