pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::at_most(StatValue::ControllerTurn, 0),
                event: &TriggerCondition::SelfAttacksOrBlocks,
            },
            &[Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Fixed(1),
                power: 1,
                toughness: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Fixed(1),
                power: 1,
                toughness: 1,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
