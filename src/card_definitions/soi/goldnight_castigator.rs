pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 9),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::DoubleDamageToController,
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                1,
                ReplacementSpec::DoubleDamageToSelf,
            )],
        },
    ],
    ..CardRules::EMPTY
};
