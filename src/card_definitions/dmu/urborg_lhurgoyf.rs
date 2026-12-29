const CREATURES: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
    multiplier: 1,
    offset: 0,
};
const SIZE: DynamicStats = DynamicStats {
    power: Some(CREATURES),
    toughness: Some(StatExpr {
        offset: 1,
        ..CREATURES
    }),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(SIZE)],
    }],
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost::with_symbols(0, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black]),
        ]),
        entry_mill_per_kick: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
