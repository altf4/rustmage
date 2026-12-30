const FIRST_STRIKE_AFTER_ANOTHER_KNIGHT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(
        KeywordGrant::source(Keywords::FIRST_STRIKE)
            .when(StatValue::OtherSubtypeEnteredThisTurn("Knight")),
    )],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: FIRST_STRIKE_AFTER_ANOTHER_KNIGHT,
    ..CardRules::EMPTY
};
