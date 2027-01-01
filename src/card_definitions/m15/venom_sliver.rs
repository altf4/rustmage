pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Sliver"],
            creature_only: true,
            other: false,
            legendary: false,
            keywords: Keywords::DEATHTOUCH,
        }],
    }],
    ..CardRules::EMPTY
};
