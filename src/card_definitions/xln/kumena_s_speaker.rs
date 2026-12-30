// Direct typed rules from the pinned Oracle and XMage sources.
const DO_YOU_CONTROL: CountFilter = CountFilter::controlled(0);
const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Sum(&[
            StatValue::Count(CountFilter {
                subtype: Some("Merfolk"),
                other: true,
                ..DO_YOU_CONTROL
            }),
            StatValue::Count(CountFilter {
                kind: LAND_KIND,
                subtype: Some("Island"),
                ..DO_YOU_CONTROL
            }),
        ]),
        minimum: 1,
    },
    1,
    1,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
