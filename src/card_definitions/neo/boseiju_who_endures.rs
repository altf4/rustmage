pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 1, 0,
            ]))],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                colored: [0, 0, 0, 0, 1, 0],
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 16 | 32,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                TargetRule::Filtered {
                    base: &TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 2,
                        relation: 1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    predicate: &TargetPredicate::Nonbasic,
                },
            ])),
            program: &[
                Instruction::Destroy,
                Instruction::MayTargetController { skip: 1 },
                Instruction::SearchTargetController(SearchSpec {
                    filter: SearchFilter::AllOf(&[
                        SearchFilter::Land,
                        SearchFilter::AnyOf(&[
                            SearchFilter::Subtype("Plains"),
                            SearchFilter::Subtype("Island"),
                            SearchFilter::Subtype("Swamp"),
                            SearchFilter::Subtype("Mountain"),
                            SearchFilter::Subtype("Forest"),
                        ]),
                    ]),
                    maximum: 1,
                    destination: SearchDestination::Battlefield,
                    tapped: false,
                    reveal: false,
                }),
            ],
        },
    ],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            1,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
