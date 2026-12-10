const CREATURES: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 1,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    }),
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
        fragments: &[StaticAbilityFragment::DynamicStats(0, SIZE)],
    }],
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 0,
            },
        ]),
        entry_mill_per_kick: 3,
        dynamic_stats: Some(SIZE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
