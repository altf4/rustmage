const GRANT: KeywordGrant = KeywordGrant::matching(CreatureFilter::YOURS, Keywords::VIGILANCE)
    .when(StatValue::SourceEnchanted);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
    }],
    ..CardRules::EMPTY
};
