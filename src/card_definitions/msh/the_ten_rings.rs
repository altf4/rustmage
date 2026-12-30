// Direct typed behavior from complete frozen Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSize(10)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::ControllerHandSize, 9),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::ControllerHandDeficit(10),
        )],
    )],
    ..CardRules::EMPTY
};
