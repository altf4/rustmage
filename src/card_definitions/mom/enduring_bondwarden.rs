pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),

    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Backup,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantBackupAbilities(BackupGrants {
                    triggers: &[1],
                    ..BackupGrants::NONE
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::PutSavedCounters {
                from: TriggerObject::Source,
                subject: Subject::Targets,
            }],
        },
    ],
    ..CardRules::EMPTY
};
