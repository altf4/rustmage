pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::surveil(1),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GraveyardCards,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::may_if(OptionalCondition::TransformableSource, 1),
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};
