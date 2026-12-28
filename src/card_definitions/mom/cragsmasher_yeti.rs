const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Hand,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Backup,
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::GrantBackupAbilities(BackupGrants {
                keywords: Keywords::TRAMPLE,
                ..BackupGrants::NONE
            }),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        cycling: true,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Mountain"),
            1,
        ))],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
