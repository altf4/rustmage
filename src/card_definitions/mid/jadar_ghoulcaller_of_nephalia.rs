pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Threshold {
                value: StepValue::ControlledCreaturesWithKeyword(Keywords::DECAYED),
                minimum: None,
                maximum: Some(0),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(8111),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
