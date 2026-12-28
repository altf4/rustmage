pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::StaticModifier(StaticModifier {
            own_turn: false,
            requires_life_gain: false,
            filter: CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        })],
    }],
    ..CardRules::EMPTY
};
