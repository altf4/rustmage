// Direct typed behavior; complete pinned Oracle and XMage source reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_CREATURES, 3),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
