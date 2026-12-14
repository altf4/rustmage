pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackWithoutDefenderIf(
            StatValue::ControlledCreaturePowerAtLeast {
                minimum: 4,
                other: false,
            },
        )],
    }],
    ..CardRules::EMPTY
};
