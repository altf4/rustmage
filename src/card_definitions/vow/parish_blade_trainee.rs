pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::PutSavedCounters {
                from: TriggerObject::Event,
                subject: Subject::Targets,
            }],
        },
    ],
    ..CardRules::EMPTY
};
