pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::mill(PlayerSet::Opponent, 3)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                event: &TriggerCondition::OPPONENT_UPKEEP,
            },
            &[Instruction::mill(PlayerSet::Opponent, 3)],
        ),
    ],
    ..CardRules::EMPTY
};
