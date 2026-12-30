const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::HasColor {
        filter: CountFilter::controlled(0),
        color: ChoiceColor::Red,
    },
    1,
    0,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FIRST_STRIKE).when(
                StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::Red,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
