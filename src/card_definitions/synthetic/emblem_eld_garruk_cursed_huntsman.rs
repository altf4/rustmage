const TEAM: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const BOOST: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: TEAM,
    stats: Stats {
        power: 3,
        toughness: 3,
    },
};
const TRAMPLE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: TEAM,
    source_only: false,
    own_turn: false,
    keywords: Keywords::TRAMPLE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::StaticModifier(0, BOOST),
            StaticAbilityFragment::KeywordGrant(0, TRAMPLE),
        ],
    }],
    extras: &CardExtras {
        static_modifiers: &[BOOST],
        keyword_grants: &[TRAMPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
