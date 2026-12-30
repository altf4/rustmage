pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::TRAMPLE,
    activated: &[
        ActivatedAbility::crew::<2>(),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::SacrificePermanents(2),
                        filter: SacrificeFilter {
                            subtype: Some("Treasure"),
                            ..SacrificeFilter::ANY
                        },
                    }),
                    ..ActivationCost::ZERO
                },
                &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            )
        },
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
