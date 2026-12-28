pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            0,
            KeywordGrant {
                condition: None,
                requires_life_gain: false,
                filter: CreatureFilter::YOURS,
                source_only: false,
                own_turn: false,
                keywords: Keywords::MENACE,
            },
        )],
    }],
    extras: &CardExtras {
        keyword_grants: &[KeywordGrant {
            condition: None,
            requires_life_gain: false,
            filter: CreatureFilter::YOURS,
            source_only: false,
            own_turn: false,
            keywords: Keywords::MENACE,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
