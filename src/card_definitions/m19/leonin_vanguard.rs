// Direct typed behavior; complete pinned Oracle and XMage source reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Threshold {
                value: StepValue::Creatures,
                minimum: Some(3),
                maximum: None,
            },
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
