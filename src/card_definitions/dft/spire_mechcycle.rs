// Complete Oracle/XMage: permanent animation and a deduplicated live other Mount/Vehicle count.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HASTE,
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::FilteredCost {
                            action: CostAction::TapPermanents(1),
                            any: &[CostMatch::Subtype("Mount"), CostMatch::Subtype("Vehicle")],
                        },
                        filter: SacrificeFilter {
                            other: true,
                            ..SacrificeFilter::ANY
                        },
                    }),
                    ..ActivationCost::ZERO
                },
                &[
                    Instruction::animate(
                        Subject::Source,
                        &AnimationSpec {
                            artifact: true,
                            creature_types: AnimationCreatureTypes::Unchanged,
                            base: None,
                            keywords: Keywords::NONE,
                            duration: AnimationDuration::Permanent,
                        },
                    ),
                    Instruction::PutCounters {
                        subject: Subject::Source,
                        kind: CounterKind::PlusOne,
                        amount: AmountValue::Stat(StatValue::CountUnion(&[
                            CountFilter {
                                subtype: Some("Mount"),
                                other: true,
                                ..CountFilter::controlled(0)
                            },
                            CountFilter {
                                subtype: Some("Vehicle"),
                                other: true,
                                ..CountFilter::controlled(0)
                            },
                        ])),
                    },
                ],
            )
        },
        ActivatedAbility::crew::<2>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 4,
        }),
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
