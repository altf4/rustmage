pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Warrior"),
                required_kinds: CREATURE_KIND,
                ..CreatureFilter::OTHER_YOURS
            },
            Keywords::VIGILANCE,
        ))],
    }],
    ..CardRules::EMPTY
};
