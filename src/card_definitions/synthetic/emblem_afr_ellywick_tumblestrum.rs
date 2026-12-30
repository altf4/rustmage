const ABILITIES: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::YOURS,
    Keywords::TRAMPLE.union(Keywords::HASTE),
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(ABILITIES),
        StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::DistinctDungeonsCompleted,
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
