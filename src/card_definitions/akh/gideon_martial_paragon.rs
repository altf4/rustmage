const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};
const CREATURES: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: 0,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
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
            program: &[Instruction::UntapPermanentGroupAndGrow {
                filters: &[CREATURES],
                power: 1,
                toughness: 1,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::AnimateSource(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Human", "Soldier"]),
                    base: Some((5, 5)),
                    keywords: Keywords::INDESTRUCTIBLE,
                    duration: AnimationDuration::EndOfTurn,
                }),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-10),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::GrowPlayerCreatures {
                    players: PlayerSet::Controller,
                    power: 2,
                    toughness: 2,
                },
                Instruction::TapPermanentGroup(&[BattlefieldFilter {
                    relation: 1,
                    ..CREATURES
                }]),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
