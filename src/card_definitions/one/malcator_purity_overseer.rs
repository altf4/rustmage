const CREATE_GOLEM: &[Instruction] = &[Instruction::create_tokens(Card(6682), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: CREATE_GOLEM,
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::ArtifactEntriesThisTurn,
                    minimum: Some(3),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::NONE,
            program: CREATE_GOLEM,
        },
    ],
    ..CardRules::EMPTY
};
