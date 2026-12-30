const HANDS: StatExpr = StatExpr {
    value: StatValue::Sum(&[StatValue::ControllerHandSize, StatValue::OpponentHandSize]),
    multiplier: 1,
    offset: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(HANDS),
            toughness: Some(HANDS),
        })],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
