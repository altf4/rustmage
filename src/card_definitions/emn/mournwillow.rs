pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::ProhibitBlocksByPowerThisTurn {
            players: PlayerSet::Each,
            maximum: AmountValue::Fixed(2),
        }],
    )],
    ..CardRules::EMPTY
};
