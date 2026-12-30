const BONUS: ScalingModifier =
    ScalingModifier::source(StatValue::OtherNamedCreatures("Seven Dwarves"), 1, 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    deck_limit: Some(7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
