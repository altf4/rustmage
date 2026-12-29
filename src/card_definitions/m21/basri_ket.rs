pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::NontokenAttackDeclaration,
                ability: 0,
                once: false,
            }],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(9842))],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::CreateTokensAttacking {
            token: Card(5318),
            amount: AmountValue::DeclaredAttackerCount,
            tapped: true,
        }],
    )],
    ..CardRules::EMPTY
};
