const ALLY: StatValue = StatValue::AtLeast {
    value: &StatValue::Sum(&[
        StatValue::HasColor {
            filter: CountFilter::controlled(0),
            color: ChoiceColor::Red,
        },
        StatValue::HasColor {
            filter: CountFilter::controlled(0),
            color: ChoiceColor::White,
        },
    ]),
    minimum: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FIRST_STRIKE).when(ALLY),
            ),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(ALLY, 1, 0)),
        ],
    }],
    ..CardRules::EMPTY
};
