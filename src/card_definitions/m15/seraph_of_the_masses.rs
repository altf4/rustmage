pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(CREATURES),
            toughness: Some(CREATURES),
        })],
    }],
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const CREATURES: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
    multiplier: 1,
    offset: 0,
};
