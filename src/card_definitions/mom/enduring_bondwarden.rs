pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),

    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Backup,
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::GrantBackupAbilities(BackupGrants {
                    triggers: &[1],
                    ..BackupGrants::NONE
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::PutSourceCountersOnTargets],
        },
    ],
    ..CardRules::EMPTY
};
