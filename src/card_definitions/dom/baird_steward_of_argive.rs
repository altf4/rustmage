pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
