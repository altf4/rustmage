pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::PROTECTION_WHITE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
