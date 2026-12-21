const LAND_COUNT: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_LANDS,
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(LAND_COUNT),
    toughness: Some(LAND_COUNT),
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
        adventure_identity: Some("Beanstalk Giant // Fertile Footsteps"),
        adventure_spell: Some(Card::from_catalogue_id(10511)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
