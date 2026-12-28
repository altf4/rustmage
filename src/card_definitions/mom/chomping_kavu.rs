// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
