pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Ascend],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::HasCitysBlessing,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RevealTopToHandDrainManaValue],
    }],
    ..CardRules::EMPTY
};
