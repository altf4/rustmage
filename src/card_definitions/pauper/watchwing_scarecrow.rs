pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::White,
                }),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FLYING).when(StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::Blue,
                }),
            )],
        },
    ],
    ..CardRules::EMPTY
};
