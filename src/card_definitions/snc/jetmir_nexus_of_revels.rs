const CONTROLLED_CREATURES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
});
const fn threshold(minimum: u16) -> StatValue {
    StatValue::AtLeast {
        value: &CONTROLLED_CREATURES,
        minimum,
    }
}
const fn grant(condition: StatValue, keywords: Keywords) -> KeywordGrant {
    KeywordGrant::matching(CreatureFilter::YOURS, keywords).when(condition)
}
const VIGILANCE: KeywordGrant = grant(threshold(3), Keywords::VIGILANCE);
const TRAMPLE: KeywordGrant = grant(threshold(6), Keywords::TRAMPLE);
const DOUBLE_STRIKE: KeywordGrant = grant(threshold(9), Keywords::DOUBLE_STRIKE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(VIGILANCE),
                StaticAbilityFragment::CreatureGroupScaling {
                    filters: &[CreatureFilter::YOURS],
                    value: threshold(3),
                    stats: Stats {
                        power: 1,
                        toughness: 0,
                    },
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(TRAMPLE),
                StaticAbilityFragment::CreatureGroupScaling {
                    filters: &[CreatureFilter::YOURS],
                    value: threshold(6),
                    stats: Stats {
                        power: 1,
                        toughness: 0,
                    },
                },
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(DOUBLE_STRIKE),
                StaticAbilityFragment::CreatureGroupScaling {
                    filters: &[CreatureFilter::YOURS],
                    value: threshold(9),
                    stats: Stats {
                        power: 1,
                        toughness: 0,
                    },
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
