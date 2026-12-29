pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::scry(1),
                    Instruction::MayPayCosts {
                        costs: &[ResolutionCost {
                            objects: Some(ResolutionObjectCost {
                                cost: AdditionalCost {
                                    kind: EffectChoiceKind::TapPermanents(1),
                                    filter: SacrificeFilter::ARTIFACT,
                                },
                                count: 1,
                            }),
                            ..ResolutionCost::FREE
                        }],
                        skip: 1,
                    },
                    Instruction::draw(1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::CreateTokensWithTemporaryKeywords {
                    token: Card::from_catalogue_id(5266),
                    amount: AmountValue::Fixed(2),
                    keywords: Keywords::HASTE,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-4),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(6975))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
