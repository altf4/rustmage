const TWICE_DOMAIN: StatExpr = StatExpr {
    value: StatValue::ControllerDomain,
    multiplier: 2,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(TWICE_DOMAIN),
    toughness: Some(TWICE_DOMAIN),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, STATS)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
