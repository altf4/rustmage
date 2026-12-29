const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Hand,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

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
        cost: ActivationCost {
            discard: true,
            ..ActivationCost::mana(generic(2))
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
