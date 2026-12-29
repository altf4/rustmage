pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::CreatureDied,
        },
        &[Instruction::create_tokens(Card(5258), 1)],
    )],
    ..CardRules::EMPTY
};
