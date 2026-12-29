pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: StatValue::HasColor {
                    filter: CountFilter::controlled(0),
                    color: ChoiceColor::Blue,
                },
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: one(TargetRule::NONLAND_PERMANENT),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
