const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Permanent,
            }),
            program: &[Instruction::PreventDamageFromTargetsUntilNextTurn],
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
                    base: Some((4, 4)),
                    keywords: Keywords::INDESTRUCTIBLE,
                    duration: AnimationDuration::EndOfTurn,
                }),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateEmblem(Card(17527))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
