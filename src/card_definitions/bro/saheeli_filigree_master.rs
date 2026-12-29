pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::scry(1),
                Instruction::may_pay(
                    &[ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost {
                                kind: EffectChoiceKind::TapPermanents(1),
                                filter: SacrificeFilter::ARTIFACT,
                            },
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    1,
                ),
                Instruction::draw(1),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::CreateTokensWithTemporaryKeywords {
                token: Card::from_catalogue_id(5266),
                amount: AmountValue::Fixed(2),
                keywords: Keywords::HASTE,
            }],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6975))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
