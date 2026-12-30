pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DEATHTOUCH).when(StatValue::HasColor {
                filter: CountFilter::controlled(0),
                color: ChoiceColor::Green,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
