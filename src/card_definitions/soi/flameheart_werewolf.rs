pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
            &[Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(2),
                remember_subtype: None,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
