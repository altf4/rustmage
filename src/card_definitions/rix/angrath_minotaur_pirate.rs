// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            targets: one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            program: &[Instruction::DamageTargetAndPermanents {
                target_group: 0,
                player_group: 0,
                target_amount: 1,
                permanent_amount: 1,
                kinds: CREATURE_KIND,
                excluded_kinds: 0,
            }],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Pirate"),
            }),
            program: &[Instruction::RETURN_TO_HAND],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-11),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::DestroyTargetPlayersCreaturesRememberPower(0),
                Instruction::DamagePlayerByRememberedCreaturePower,
            ],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
