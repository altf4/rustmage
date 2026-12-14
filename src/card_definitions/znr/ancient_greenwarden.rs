pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::PlayLandFromGraveyard,
            StaticAbilityFragment::AdditionalTriggers {
                scope: AdditionalTriggerScope::ControlledLandEntry,
                condition: StatValue::Fixed(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
