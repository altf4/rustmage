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
const CREATURES: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const POWER: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CREATURES,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const fn threshold(minimum: u16) -> StatValue {
    StatValue::AtLeast {
        value: &CONTROLLED_CREATURES,
        minimum,
    }
}
const fn grant(condition: StatValue, keywords: Keywords) -> KeywordGrant {
    KeywordGrant {
        condition: Some(condition),
        requires_life_gain: false,
        filter: CREATURES,
        source_only: false,
        own_turn: false,
        keywords,
    }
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
                StaticAbilityFragment::KeywordGrant(0, VIGILANCE),
                StaticAbilityFragment::ConditionalCreatureModifier {
                    condition: threshold(3),
                    modifier: POWER,
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(1, TRAMPLE),
                StaticAbilityFragment::ConditionalCreatureModifier {
                    condition: threshold(6),
                    modifier: POWER,
                },
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::KeywordGrant(2, DOUBLE_STRIKE),
                StaticAbilityFragment::ConditionalCreatureModifier {
                    condition: threshold(9),
                    modifier: POWER,
                },
            ],
        },
    ],
    extras: &CardExtras {
        keyword_grants: &[VIGILANCE, TRAMPLE, DOUBLE_STRIKE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
