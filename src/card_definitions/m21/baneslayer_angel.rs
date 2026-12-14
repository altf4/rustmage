pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::LIFELINK),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Demon")],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Dragon")],
        },
    ],
    ..CardRules::EMPTY
};
