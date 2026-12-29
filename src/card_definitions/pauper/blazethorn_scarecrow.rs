pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HASTE).when(StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::Red,
                }),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::WITHER).when(StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::Green,
                }),
            )],
        },
    ],
    ..CardRules::EMPTY
};
