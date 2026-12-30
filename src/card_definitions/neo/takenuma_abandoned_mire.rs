pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
                },
                &[
                    Instruction::mill(PlayerSet::Controller, 3),
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::ReturnGraveyardToHandMatching(SearchFilter::Kinds(
                            CREATURE_KIND | PLANESWALKER_KIND,
                        )),
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter::ANY,
                        amount: AmountValue::Fixed(1),
                        optional_skip: None,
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
