pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::ControllerLifeBelowStarting, 1),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::SetPlayersLife {
            players: PlayerSet::Controller,
            value: ResolvedStatValue::StartingLife,
        }],
    )],
    ..CardRules::EMPTY
};
