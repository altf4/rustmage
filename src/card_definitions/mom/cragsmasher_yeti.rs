pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::TRAMPLE,
                ..BackupGrants::NONE
            }),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        cycling: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Mountain"),
                1,
            ))],
        )
    }],
    ..CardRules::EMPTY
};
