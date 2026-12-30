const SIZE: StatExpr = StatExpr {
    value: StatValue::CONTROLLER_CREATURES,
    multiplier: 1,
    offset: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(SIZE),
            toughness: Some(SIZE),
        })],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(18164),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
