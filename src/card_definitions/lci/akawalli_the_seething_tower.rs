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
                StaticAbilityFragment::ScalingModifier(ScalingModifier {
                    subject: Subject::Source,
                    value: StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            zone: CountZone::Graveyard,
                            relation: 0,
                            kind: 371,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        }),
                        minimum: 4,
                    },
                    stats: Stats {
                        power: 2,
                        toughness: 2,
                    },
                }),
                StaticAbilityFragment::KeywordGrant(KeywordGrant {
                    condition: Some(StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            zone: CountZone::Graveyard,
                            relation: 0,
                            kind: 371,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        }),
                        minimum: 4,
                    }),
                    requires_life_gain: false,
                    filter: CreatureFilter::YOURS,
                    source_only: true,
                    own_turn: false,
                    keywords: Keywords::TRAMPLE,
                }),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::ScalingModifier(ScalingModifier {
                    subject: Subject::Source,
                    value: StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            zone: CountZone::Graveyard,
                            relation: 0,
                            kind: 371,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        }),
                        minimum: 8,
                    },
                    stats: Stats {
                        power: 2,
                        toughness: 2,
                    },
                }),
                StaticAbilityFragment::StaticRuleGrant(KeywordGrant {
                    condition: Some(StatValue::AtLeast {
                        value: &StatValue::Count(CountFilter {
                            zone: CountZone::Graveyard,
                            relation: 0,
                            kind: 371,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        }),
                        minimum: 8,
                    }),
                    requires_life_gain: false,
                    filter: CreatureFilter::YOURS,
                    source_only: true,
                    own_turn: false,
                    keywords: Keywords::MAX_ONE_BLOCKER,
                }),
            ],
        },
    ],
    ..CardRules::EMPTY
};
