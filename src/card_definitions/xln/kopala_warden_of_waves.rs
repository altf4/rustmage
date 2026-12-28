pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentTargetSubtypeBundleTax {
            subtype: CreatureType::printed("Merfolk"),
            generic: 2,
        }],
    }],
    ..CardRules::EMPTY
};
