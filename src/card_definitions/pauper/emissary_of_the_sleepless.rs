pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::CreatureDied,
        },
        &[Instruction::create_tokens(Card(5342), 1)],
    )],
    ..CardRules::EMPTY
};
