pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::StaticModifier(StaticModifier {
                own_turn: false,
                requires_life_gain: false,
                filter: CreatureFilter::YOURS,
                stats: Stats {
                    power: 0,
                    toughness: 1,
                },
            }),
            StaticAbilityFragment::KeywordGrant(KeywordGrant {
                condition: None,
                requires_life_gain: false,
                filter: CreatureFilter::YOURS,
                source_only: false,
                own_turn: false,
                keywords: Keywords::REACH,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
