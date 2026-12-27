pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Goblin", "Elemental"],
            creature_only: false,
            legendary: false,
            other: false,
            keywords: Keywords::MENACE,
        }],
    }],
    ..CardRules::EMPTY
};
