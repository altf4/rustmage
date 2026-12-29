pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
            &[Instruction::ScheduleStepWithEventObject {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(1),
                remember_subtype: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
