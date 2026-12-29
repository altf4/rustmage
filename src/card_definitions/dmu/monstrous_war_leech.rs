const GREATEST: StatExpr = StatExpr {
    value: StatValue::GreatestManaValue(CountFilter::in_your_graveyard(0)),
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(GREATEST),
    toughness: Some(GREATEST),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(STATS)],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        entry_mill_per_kick: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
