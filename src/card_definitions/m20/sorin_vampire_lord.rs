const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        self_granted_activation_templates: &[3],
        ..CardExtras::EMPTY
    },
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
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 0,
            }],
            sorcery: true,
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Any),
            program: &[
                Instruction::Damage(4),
                Instruction::GainLife(PlayerSet::Controller, 4),
            ],
            sorcery: true,
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::GrantControlledSubtypeActivationUntilEndOfTurn {
                    subtype: "Vampire",
                    ability: 3,
                },
            ],
            sorcery: true,
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
