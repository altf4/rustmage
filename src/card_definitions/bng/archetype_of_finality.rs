pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::controlled(CREATURE_KIND, false, Keywords::DEATHTOUCH),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::OpposingCreatureKeywordProhibition(
                Keywords::DEATHTOUCH,
            )],
        },
    ],
    ..CardRules::EMPTY
};
