// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::ControlsPermanentSubtypeAny(&["Vraska"]),
            event: &TriggerCondition::SelfDies,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::DeathEventPower,
        )],
    }],
    ..CardRules::EMPTY
};
