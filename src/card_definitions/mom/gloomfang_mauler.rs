pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        ))],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Hand,
        exhaust: false,
        cycling: true,
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::MENACE,
                ..BackupGrants::NONE
            }),
        ],
    }],
    ..CardRules::EMPTY
};
