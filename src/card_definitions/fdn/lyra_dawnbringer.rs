pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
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
        .union(Keywords::LIFELINK)
        .union(Keywords::FIRST_STRIKE),
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::StaticModifier(StaticModifier {
                own_turn: false,
                requires_life_gain: false,
                filter: CreatureFilter {
                    subtype: Some("Angel"),
                    ..CreatureFilter::OTHER_YOURS
                },
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }),
            StaticAbilityFragment::KeywordGrant(KeywordGrant {
                condition: None,
                requires_life_gain: false,
                filter: CreatureFilter {
                    subtype: Some("Angel"),
                    ..CreatureFilter::OTHER_YOURS
                },
                source_only: false,
                own_turn: false,
                keywords: Keywords::LIFELINK,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
