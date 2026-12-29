pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(3), Instruction::discard(2)],
    }],
    ..CardRules::EMPTY
};
