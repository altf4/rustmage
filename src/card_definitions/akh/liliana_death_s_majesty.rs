// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card::from_catalogue_id(5258),
                    amount: 1,
                    tapped: false,
                },
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnGraveyardTargetsWithCharacteristics(
                CharacteristicAddition {
                    card_types: 0,
                    creature_types: &["Zombie"],
                    colors: 1 << ChoiceColor::Black.index(),
                    duration: AnimationDuration::Permanent,
                },
            )],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyCreaturesWithoutSubtype("Zombie")],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
