// Kaito's emblem: controlled Ninjas get +1/+1.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter {
            subtype: Some("Ninja"),
            ..CreatureFilter::YOURS
        }],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
