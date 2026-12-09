// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    keywords: Keywords::COMBAT_DAMAGE_BY_TOUGHNESS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::COMBAT_DAMAGE_BY_TOUGHNESS,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
