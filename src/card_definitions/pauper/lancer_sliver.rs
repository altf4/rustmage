pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Sliver"],
            creature_only: true,
            legendary: false,
            other: false,
            keywords: Keywords::FIRST_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};
