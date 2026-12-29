pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::ReturnPaidExiledPermanentsTapped],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileSourceAndOtherPermanents {
                        count: 4,
                        all_kinds: CREATURE_KIND | ARTIFACT_KIND,
                        or_subtype: "Vehicle",
                    },
                    filter: SacrificeFilter {
                        other: true,
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana(generic(5))
            },
            &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card::from_catalogue_id(7504),
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::DelayRememberedEntrantsLeaving { ability: 0 },
            ],
        ),
        ActivatedAbility::crew::<2>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 2,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
