pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
                },
                one(TargetRule::Union(&[
                    TargetRule::opposing_permanent(ARTIFACT_KIND | ENCHANTMENT_KIND),
                    TargetRule::Filtered {
                        base: &TargetRule::opposing_permanent(LAND_KIND),
                        predicate: &TargetPredicate::Nonbasic,
                    },
                ])),
                &[
                    Instruction::DESTROY,
                    Instruction::may_for(PlayerSet::TargetController, 1),
                    Instruction::SearchFor {
                        player: PlayerSet::TargetController,
                        required: false,
                        spec: SearchSpec::to_battlefield(
                            SearchFilter::AllOf(&[
                                SearchFilter::Land,
                                SearchFilter::AnyOf(&[
                                    SearchFilter::Subtype("Plains"),
                                    SearchFilter::Subtype("Island"),
                                    SearchFilter::Subtype("Swamp"),
                                    SearchFilter::Subtype("Mountain"),
                                    SearchFilter::Subtype("Forest"),
                                ]),
                            ]),
                            1,
                            false,
                        ),
                    },
                ],
            )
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
