// Direct typed behavior from the pinned Oracle and XMage sources.
const SIZE: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
    multiplier: 1,
    offset: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(SIZE),
            toughness: Some(SIZE),
        })],
    }],
    ..CardRules::EMPTY
};
