const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::NontokenAttackDeclaration,
                ability: 0,
                once: false,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-6),
            program: &[Instruction::CreateEmblem(Card(9842))],
            ..LOYALTY
        },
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
