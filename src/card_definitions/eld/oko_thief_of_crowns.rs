const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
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
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::RemoveAbilitiesAndBecomeCreature {
                color: ChoiceColor::Green,
                creature_types: &["Elk"],
                base: (3, 3),
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-5),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::OPPOSING_CREATURE,
                    predicate: &TargetPredicate::PowerAtMost(3),
                }),
            ]),
            program: &[Instruction::ExchangeControlTargets],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
