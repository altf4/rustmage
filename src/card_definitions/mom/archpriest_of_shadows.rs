pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Backup,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantBackupAbilities(BackupGrants {
                    keywords: Keywords::DEATHTOUCH,
                    triggers: &[1],
                    ..BackupGrants::NONE
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SourceCombatDamagePlayerOrBattle,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
