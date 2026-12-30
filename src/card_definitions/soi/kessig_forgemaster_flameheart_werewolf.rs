pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
            &[Instruction::DamageToEventObject {
                amount: AmountValue::Fixed(1),
                remember_subtype: None,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::NoSpellsCastLastTurn,
                event: &TriggerCondition::EACH_UPKEEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
