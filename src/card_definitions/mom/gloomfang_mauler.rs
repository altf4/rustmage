pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        ))],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::MENACE,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
