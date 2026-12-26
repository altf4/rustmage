pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledPermanentEntry,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
