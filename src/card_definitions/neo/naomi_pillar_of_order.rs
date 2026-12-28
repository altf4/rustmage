pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::NONE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::ControlsEachPermanentType(16 | 32),
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SelfEntersOrAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(7493), 1)],
    }],
    ..CardRules::EMPTY
};
