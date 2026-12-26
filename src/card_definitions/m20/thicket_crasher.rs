pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Elemental"],
            creature_only: false,
            legendary: false,
            other: true,
            keywords: Keywords::TRAMPLE,
        }],
    }],
    ..CardRules::EMPTY
};
