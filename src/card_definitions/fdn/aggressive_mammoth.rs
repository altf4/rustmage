pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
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
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant {
            condition: None,
            requires_life_gain: false,
            filter: CreatureFilter::OTHER_YOURS,
            source_only: false,
            own_turn: false,
            keywords: Keywords::TRAMPLE,
        })],
    }],
    ..CardRules::EMPTY
};
