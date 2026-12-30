const ANTHEM: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter::YOURS],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: ANTHEM,
    ..CardRules::EMPTY
};
