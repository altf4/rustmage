pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Sliver"),
                required_kinds: CREATURE_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::FIRST_STRIKE,
        ))],
    }],
    ..CardRules::EMPTY
};
