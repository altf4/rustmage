pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            guard: StepGuard::Expression {
                value: StatValue::Sum(&[
                    StatValue::HasColor {
                        filter: CountFilter::controlled(0),
                        color: ChoiceColor::Blue,
                    },
                    StatValue::HasColor {
                        filter: CountFilter::controlled(0),
                        color: ChoiceColor::Red,
                    },
                ]),
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::discard_up_to_draw(1)],
    }],
    ..CardRules::EMPTY
};
