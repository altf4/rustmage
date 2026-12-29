const LEVEL_TWO: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::ClassLevelExactly(1),
    sorcery: true,
    ..ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        &[Instruction::GainClassLevel(2)],
    )
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDepartureBatch(
                DepartureRule::YOUR_CREATURE_DIES,
            )),
            &[Instruction::create_tokens(Card(5246), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(2),
                event: &TriggerCondition::Sacrificed {
                    filter: SacrificeFilter::ANY,
                    own_turn: false,
                },
            },
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::mill(PlayerSet::Targeted, 2)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[
                Instruction::MayPayCosts {
                    costs: &[ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost::sacrifice(SacrificeFilter {
                                nonland: true,
                                other: true,
                                ..SacrificeFilter::ANY
                            }),
                            count: 3,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::ChooseGraveyardReturnWithCounter(CounterKind::Finality),
            ],
        ),
    ],
    activated: &[
        LEVEL_TWO,
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            cost: ActivationCost {
                generic: 2,
                ..LEVEL_TWO.cost
            },
            program: &[Instruction::GainClassLevel(3)],
            ..LEVEL_TWO
        },
    ],
    ..CardRules::EMPTY
};
