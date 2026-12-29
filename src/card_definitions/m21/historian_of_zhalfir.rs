const TEFERI: StepGuard = StepGuard::Expression {
    value: StatValue::Count(CountFilter {
        subtype: Some("Teferi"),
        ..CountFilter::controlled(64)
    }),
    minimum: Some(1),
    maximum: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: TEFERI,
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
