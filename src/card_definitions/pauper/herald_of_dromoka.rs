pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Warrior"],
            creature_only: true,
            legendary: false,
            other: true,
            keywords: Keywords::VIGILANCE,
        }],
    }],
    ..CardRules::EMPTY
};
