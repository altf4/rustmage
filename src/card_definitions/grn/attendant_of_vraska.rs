// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::ControlsPermanentSubtypeAny(&["Vraska"]),
            event: &TriggerCondition::SelfDies,
        },
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DeathEventPower,
        )],
    )],
    ..CardRules::EMPTY
};
