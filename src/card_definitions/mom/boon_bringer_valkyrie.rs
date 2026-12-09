const COMBAT_KEYWORDS: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::LIFELINK);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: COMBAT_KEYWORDS,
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
                keywords: COMBAT_KEYWORDS,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
