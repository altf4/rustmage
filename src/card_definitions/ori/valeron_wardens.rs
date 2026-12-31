pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::RENOWN,
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
                Instruction::BecomeRenowned,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BecomesRenowned { source_only: false },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
