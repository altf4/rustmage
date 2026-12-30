const QUALIFIES: StatValue = StatValue::AtLeast {
    value: &StatValue::CountUnion(&[
        CountFilter {
            subtype: Some("Wolf"),
            other: true,
            ..CountFilter::controlled(0)
        },
        CountFilter {
            subtype: Some("Werewolf"),
            other: true,
            ..CountFilter::controlled(0)
        },
    ]),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier::source(QUALIFIES, 1, 0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::TRAMPLE).when(QUALIFIES),
            ),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    }],
    ..CardRules::EMPTY
};
