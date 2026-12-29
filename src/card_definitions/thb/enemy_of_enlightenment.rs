const HAND_PENALTY: ScalingModifier = ScalingModifier::source(StatValue::OpponentHandSize, -1, -1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(HAND_PENALTY)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
