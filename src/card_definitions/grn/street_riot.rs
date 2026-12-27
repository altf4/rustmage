const BONUS: StaticModifier = StaticModifier {
    own_turn: true,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const TRAMPLE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    source_only: false,
    own_turn: true,
    keywords: Keywords::TRAMPLE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::StaticModifier(0, BONUS),
            StaticAbilityFragment::KeywordGrant(0, TRAMPLE),
        ],
    }],
    extras: &CardExtras {
        static_modifiers: &[BONUS],
        keyword_grants: &[TRAMPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
