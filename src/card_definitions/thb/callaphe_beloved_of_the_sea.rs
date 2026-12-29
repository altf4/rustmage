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
            fragments: &[StaticAbilityFragment::DynamicStats(POWER)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledPermanentTargetTax {
                kinds: CREATURE_KIND | ENCHANTMENT_KIND,
                generic: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
