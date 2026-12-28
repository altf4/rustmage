pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::VIGILANCE,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
