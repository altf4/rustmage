pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantBackupAbilities(BackupGrants {
                activations: &[0],
                ..BackupGrants::NONE
            }),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
