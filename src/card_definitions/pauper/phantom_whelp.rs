pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksOrBlocks,
            &[Instruction::schedule_next(TriggerStep::EndCombat, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    ..CardRules::EMPTY
};
