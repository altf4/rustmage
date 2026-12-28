pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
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
    keywords: Keywords::NONE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant {
            condition: Some(StatValue::SourceAttacking),
            requires_life_gain: false,
            filter: CreatureFilter::YOURS,
            source_only: true,
            own_turn: false,
            keywords: Keywords::FLYING,
        })],
    }],
    ..CardRules::EMPTY
};
