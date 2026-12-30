pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::GainedLife,
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::create_tokens(Card(5276), 1)],
    )],
    ..CardRules::EMPTY
};
