pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                event: &TriggerCondition::SelfAttacksOrBlocks,
                guard: StepGuard::at_most(StatValue::SourceAttacking, 0),
            },
            &[Instruction::grow(Subject::Source, -1, -1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::grow(Subject::Source, -1, -1)],
        ),
    ],
    ..CardRules::EMPTY
};
