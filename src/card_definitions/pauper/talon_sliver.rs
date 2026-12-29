const GRANT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Sliver"),
        required_kinds: 1,
        ..CreatureFilter::ANY
    },
    Keywords::FIRST_STRIKE,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
    }],
    ..CardRules::EMPTY
};
