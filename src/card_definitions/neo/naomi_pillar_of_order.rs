pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlsEachPermanentType(ARTIFACT_KIND | ENCHANTMENT_KIND),
                1,
            ),
            event: &TriggerCondition::SelfEntersOrAttacks,
        },
        &[Instruction::create_tokens(Card(7493), 1)],
    )],
    ..CardRules::EMPTY
};
