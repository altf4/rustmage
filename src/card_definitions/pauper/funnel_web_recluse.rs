pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::CreatureDied,
        },
        &[Instruction::create_tokens(Card(5296), 1)],
    )],
    ..CardRules::EMPTY
};
