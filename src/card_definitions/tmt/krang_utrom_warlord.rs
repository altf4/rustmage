pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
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
    keywords: Keywords::FLYING
        .union(Keywords::HASTE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::INDESTRUCTIBLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant {
            condition: None,
            requires_life_gain: false,
            filter: CreatureFilter {
                artifact: true,
                ..CreatureFilter::OTHER_YOURS
            },
            source_only: false,
            own_turn: false,
            keywords: Keywords::FLYING
                .union(Keywords::HASTE)
                .union(Keywords::TRAMPLE)
                .union(Keywords::INDESTRUCTIBLE),
        })],
    }],
    ..CardRules::EMPTY
};
