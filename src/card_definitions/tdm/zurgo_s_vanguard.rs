pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mobilize {
        token: Card(5255),
        amount: AmountValue::Fixed(1),
    }])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                multiplier: 1,
                offset: 0,
            }),
            toughness: None,
        })],
    }],
    ..CardRules::EMPTY
};
