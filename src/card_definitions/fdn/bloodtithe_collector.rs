pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentLostLife,
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::Discard(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
