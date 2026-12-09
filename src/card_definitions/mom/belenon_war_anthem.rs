const ANTHEM: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter {
            relation: 0,
            other: false,
            subtype: None,
            keyword: Keywords::NONE,
            attacking: false,
            tokens: None,
            artifact: false,
        }],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: ANTHEM,
    extras: &CardExtras {
        static_ability_groups: ANTHEM,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
