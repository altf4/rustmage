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
const CREATURES: BattlefieldFilter = BattlefieldFilter::YOUR_CREATURE;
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
            program: &[Instruction::affect_group(
                &[CREATURES],
                BattlefieldGroupEffect::Untap {
                    power: 1,
                    toughness: 1,
                    keywords: Keywords::NONE,
                },
            )],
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
                Instruction::grow_creatures(CreatureSet::YOURS, 2, 2),
                Instruction::affect_group(
                    &[BattlefieldFilter {
                        relation: 1,
                        ..CREATURES
                    }],
                    BattlefieldGroupEffect::Tap,
                ),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
