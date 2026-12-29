pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::CreatureDied,
        },
        &[Instruction::ReturnRandomMatchingGraveyardCardToHand(
            CastFilter::Creature,
        )],
    )],
    ..CardRules::EMPTY
};
