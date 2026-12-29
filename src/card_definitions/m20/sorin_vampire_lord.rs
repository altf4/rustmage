const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        self_granted_activation_templates: &[3],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 0)],
            sorcery: true,
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(4), Instruction::gain_life(4)],
            sorcery: true,
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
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
            cost: ActivationCost::TAP,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
