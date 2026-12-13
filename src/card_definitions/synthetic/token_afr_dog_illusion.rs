const TWICE_HAND: StatExpr = StatExpr {
    value: StatValue::ControllerHandSize,
    multiplier: 2,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(TWICE_HAND),
    toughness: Some(TWICE_HAND),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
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
