// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule::CREATURE_DIES,
            &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedGraveyardObjectsUnderControl],
        ),
    ],
    ..CardRules::EMPTY
};
