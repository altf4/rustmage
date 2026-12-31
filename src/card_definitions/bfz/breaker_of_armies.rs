pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
    }],
    ..CardRules::EMPTY
};
