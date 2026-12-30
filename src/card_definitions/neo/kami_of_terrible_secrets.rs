pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlsEachPermanentType(ARTIFACT_KIND | ENCHANTMENT_KIND),
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::draw(1), Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
