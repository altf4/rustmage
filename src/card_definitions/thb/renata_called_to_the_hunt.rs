const DEVOTION: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Devotion(ChoiceColor::Green),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Cda,
            fragments: &[StaticAbilityFragment::DynamicStats(DEVOTION)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OtherControlledEntryCountersByManaValue {
                    filter: ReplacementFilter::Creature,
                    kind: CounterKind::PlusOne,
                    maximum: 0,
                    at_most: 1,
                    above: 1,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
