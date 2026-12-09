const INDESTRUCTIBLE: KeywordGrant = KeywordGrant {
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
    source_only: true,
    own_turn: true,
    keywords: Keywords::INDESTRUCTIBLE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::CannotBeTargetedByOpposingSourcesWithoutColor(
                    ChoiceColor::Green,
                ),
            ],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(0, INDESTRUCTIBLE)],
        },
    ],
    extras: &CardExtras {
        uncounterable: true,
        keyword_grants: &[INDESTRUCTIBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
