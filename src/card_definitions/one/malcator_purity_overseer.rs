const CREATE_GOLEM: &[Instruction] = &[Instruction::CreateTokens {
    token: Card(6682),
    amount: 1,
    tapped: false,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: CREATE_GOLEM,
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::ArtifactEntriesThisTurn,
                    minimum: Some(3),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: CREATE_GOLEM,
        },
    ],
    ..CardRules::EMPTY
};
