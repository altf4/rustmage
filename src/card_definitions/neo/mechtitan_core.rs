pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnPaidExiledPermanentsTapped],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                generic: 5,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileSourceAndOtherPermanents {
                        count: 4,
                        all_kinds: 1 | 16,
                        or_subtype: "Vehicle",
                    },
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        other: true,
                        nonland: false,
                        tokens: None,
                        subtype: None,
                        source_only: false,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card::from_catalogue_id(7504),
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::DelayRememberedEntrantsLeaving { ability: 0 },
            ],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost::ZERO,
            targets: TargetPlan::NONE,
            program: &[Instruction::Crew { minimum: 2 }],
        },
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
