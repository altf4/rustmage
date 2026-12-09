pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::FLASH.union(Keywords::HEXPROOF),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::HEXPROOF,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
