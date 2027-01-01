pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 2),
    triggers: &[
        TriggeredAbility::dies(&[Instruction::ScheduleDeathCardsAtOwnersNextUpkeep { ability: 1 }]),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedGraveyardObjectsTappedToOwners],
        ),
    ],
    ..CardRules::EMPTY
};
