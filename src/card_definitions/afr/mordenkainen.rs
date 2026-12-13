pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::BottomHand,
                    filter: SacrificeFilter {
                        kinds: 0,
                        other: false,
                        subtype: None,
                        source_only: false,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        keywords: Keywords::NONE,
                    },
                    players: PlayerSet::Controller,
                    amount: 1,
                    optional_skip: None,
                },
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8681),
                amount: 1,
                tapped: false,
            }],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-10),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExchangeHandAndLibrary,
                Instruction::ShuffleYourLibrary,
                Instruction::CreateEmblem(Card::from_catalogue_id(8691)),
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
