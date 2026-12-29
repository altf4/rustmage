pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::CONTROLLER_TAPPED_CREATURES, 1),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(16002), 1)],
    }],
    ..CardRules::EMPTY
};
