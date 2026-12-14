const POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::CardTypes(CountFilter {
            zone: CountZone::Graveyard,
            relation: 1,
            kind: 0,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: true,
        }),
        multiplier: 1,
        offset: 1,
    }),
    toughness: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, POWER)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(POWER),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
