pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),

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
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::opposing_permanent(
                CREATURE_KIND | ARTIFACT_KIND,
            )),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
