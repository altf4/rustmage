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
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledAttackWithAtLeastExceptPlaneswalkerSubtype {
            subtype: "Gideon",
            minimum: 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersOnDeclaredAttackers {
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::AnimateSourceColored(
                    AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Named(&["Soldier"]),
                        base: Some((5, 5)),
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    1,
                ),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-9),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ExileSourceAndBattlefieldGroup(&[
                BattlefieldFilter {
                    kinds: 1,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                },
            ])],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
