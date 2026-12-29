pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    subtype: Some("Chandra"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                }),
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SelfAttacks,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
