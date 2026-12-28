pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Attacked,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(15994), 1)],
    }],
    ..CardRules::EMPTY
};
