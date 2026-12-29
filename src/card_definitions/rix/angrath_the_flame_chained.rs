// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            program: &[
                Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            ],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::GainControlUntilEndTurn,
                Instruction::Untap(Subject::Targets),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
                Instruction::ScheduleNextEndStepWithTargets { ability: 0 },
            ],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            program: &[Instruction::LoseLifeForOwnGraveyardSize(
                PlayerSet::Opponent,
            )],
            ..ABILITY
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeDelayedBattlefieldObjectsAtMostManaValue(3)],
    }],
    ..CardRules::EMPTY
};
