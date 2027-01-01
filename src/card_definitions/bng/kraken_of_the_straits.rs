pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerBelow(StatValue::Count(
                CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(LAND_KIND)
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
