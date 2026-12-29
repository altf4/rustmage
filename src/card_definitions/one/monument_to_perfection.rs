const ACTIVATION: ActivatedAbility =
    ActivatedAbility::untargeted(ActivationCost::mana(generic(3)), &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ACTIVATION.cost
            },
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[
                    SearchFilter::Land,
                    SearchFilter::AnyOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Sphere"),
                        SearchFilter::Subtype("Locus"),
                    ]),
                ]),
                1,
            ))],
            ..ACTIVATION
        },
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::DistinctBasicOrTypedLandNames(&["Sphere", "Locus"]),
                9,
            ),
            program: &[
                Instruction::RemoveAbilities {
                    subject: Subject::Source,
                    duration: AnimationDuration::Permanent,
                },
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Named(&["Phyrexian", "Construct"]),
                        base: Some((9, 9)),
                        keywords: Keywords::INDESTRUCTIBLE,
                        duration: AnimationDuration::Permanent,
                    },
                ),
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
