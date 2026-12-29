pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(6681), 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::OpponentPoisonCounters,
                    minimum: Some(3),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawChosenCreatureToxic],
        },
    ],
    ..CardRules::EMPTY
};
