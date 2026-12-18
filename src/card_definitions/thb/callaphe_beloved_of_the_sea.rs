const POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Devotion(ChoiceColor::Blue),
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
            fragments: &[StaticAbilityFragment::DynamicStats(0, POWER)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledPermanentTargetTax {
                kinds: 1 | 32,
                generic: 1,
            }],
        },
    ],
    extras: &CardExtras {
        dynamic_stats: Some(POWER),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
