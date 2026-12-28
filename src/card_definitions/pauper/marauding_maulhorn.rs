pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttacksEachCombatUnless(
            StatValue::ControlsCreatureNamed("Advocate of the Beast"),
        )],
    }],
    ..CardRules::EMPTY
};
