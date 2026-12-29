pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    subtype: Some("Warrior"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
