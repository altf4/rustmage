pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 256)),
                minimum: Some(4),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            }),
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
