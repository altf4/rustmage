pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombatUnless(
            StatValue::Count(CountFilter {
                subtype: Some("Ally"),
                other: true,
                ..CountFilter::controlled(0)
            }),
        )],
    }],
    ..CardRules::EMPTY
};
