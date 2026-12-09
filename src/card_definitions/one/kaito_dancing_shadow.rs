const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureCombatDamagePlayerCohort,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayReturnCombatDamageContributor,
            Instruction::AllowSourceLoyaltyTwiceIfReturned,
        ],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            program: &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateTokens {
                token: Card(6684),
                amount: 1,
                tapped: false,
            }],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
