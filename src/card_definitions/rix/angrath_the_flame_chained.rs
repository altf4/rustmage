// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            sorcery: true,
            program: &[
                Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            ],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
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
            cost: ActivationCost::loyalty(-8),
            sorcery: true,
            program: &[Instruction::LoseLifeForOwnGraveyardSize(
                PlayerSet::Opponent,
            )],
            ..ABILITY
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::SacrificeDelayedBattlefieldObjectsAtMostManaValue(3)],
    )],
    ..CardRules::EMPTY
};
