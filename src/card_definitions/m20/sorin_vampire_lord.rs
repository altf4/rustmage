pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        self_granted_activation_templates: &[3],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 2, 0)],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::Any),
            &[Instruction::damage(4), Instruction::gain_life(4)],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::GrantControlledSubtypeActivationUntilEndOfTurn {
                    subtype: "Vampire",
                    ability: 3,
                },
            ],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
