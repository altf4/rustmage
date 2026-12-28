pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::FLYING,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
