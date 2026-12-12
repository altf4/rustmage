pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::SourceEnteredThisTurn(true),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PhaseOut(Subject::Source)],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::DeclaredAttackersThisTurn,
                        minimum: None,
                        maximum: Some(0),
                    },
                    skip: 1,
                },
                Instruction::Discard(PlayerSet::Controller, 1),
            ],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card(7494),
                amount: 1,
                tapped: false,
            }],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateEmblem(Card(7507))],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
