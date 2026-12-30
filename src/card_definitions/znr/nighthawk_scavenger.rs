const POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::CardTypes(CountFilter::graveyard(CastRelation::Opponent, 0)),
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
        fragments: &[StaticAbilityFragment::DynamicStats(POWER)],
    }],
    ..CardRules::EMPTY
};
