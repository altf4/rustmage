pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::controlled(CREATURE_KIND, false, Keywords::HEXPROOF),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::OpposingCreatureKeywordProhibition(
                Keywords::HEXPROOF,
            )],
        },
    ],
    ..CardRules::EMPTY
};
