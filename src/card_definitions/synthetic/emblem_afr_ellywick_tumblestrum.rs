const CREATURES: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const ABILITIES: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CREATURES,
    source_only: false,
    own_turn: false,
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(0, ABILITIES),
        StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CREATURES],
            value: StatValue::DistinctDungeonsCompleted,
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: GROUPS,
    extras: &CardExtras {
        keyword_grants: &[ABILITIES],
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
