pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK).when(StatValue::Sum(&[
                StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::White,
                },
                StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::Black,
                },
            ])),
        )],
    }],
    ..CardRules::EMPTY
};
