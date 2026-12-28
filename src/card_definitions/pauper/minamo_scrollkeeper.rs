pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdjustMaximumHandSize {
            opponent: false,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
