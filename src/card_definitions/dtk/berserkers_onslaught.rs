pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            Keywords::DOUBLE_STRIKE,
        ))],
    }],
    ..CardRules::EMPTY
};
