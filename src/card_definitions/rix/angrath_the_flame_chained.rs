// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE),
            &[
                Instruction::GainControlUntilEndTurn,
                Instruction::Untap(Subject::Targets),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
                Instruction::ScheduleNextEndStepWithTargets { ability: 0 },
            ],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::LoseLifeForOwnGraveyardSize(
                PlayerSet::Opponent,
            )],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::SacrificeDelayedBattlefieldObjectsAtMostManaValue(3)],
    )],
    ..CardRules::EMPTY
};
