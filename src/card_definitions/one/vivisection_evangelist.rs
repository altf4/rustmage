pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::OpponentPoisonCounters,
                minimum: Some(3),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
