pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::DEATHTOUCH)
                    .when(StatValue::ControlsEachPermanentType(ARTIFACT_KIND)),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::MENACE)
                    .when(StatValue::ControlsEachPermanentType(ENCHANTMENT_KIND)),
            )],
        },
    ],
    ..CardRules::EMPTY
};
