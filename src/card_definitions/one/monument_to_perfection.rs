const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 3,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ACTIVATION.cost
            },
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Land,
                    SearchFilter::AnyOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Sphere"),
                        SearchFilter::Subtype("Locus"),
                    ]),
                ]),
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            })],
            ..ACTIVATION
        },
        ActivatedAbility {
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::DistinctBasicOrTypedLandNames(&["Sphere", "Locus"]),
                minimum: 9,
            },
            program: &[
                Instruction::RemoveAbilities {
                    subject: Subject::Source,
                    duration: AnimationDuration::Permanent,
                },
                Instruction::AnimateSource(AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Phyrexian", "Construct"]),
                    base: Some((9, 9)),
                    keywords: Keywords::INDESTRUCTIBLE,
                    duration: AnimationDuration::Permanent,
                }),
                Instruction::GrantToxic {
                    subject: Subject::Source,
                    amount: 9,
                    duration: AnimationDuration::Permanent,
                },
            ],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
