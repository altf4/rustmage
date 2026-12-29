pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DOUBLE_STRIKE).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
                minimum: 3,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
