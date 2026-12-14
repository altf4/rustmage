const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: true,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Loyalty,
            amount: 1,
        }],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 2,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::Untap,
                Instruction::May { skip: 1 },
                Instruction::AnimateTargets(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HASTE.union(Keywords::MENACE),
                    duration: AnimationDuration::EndOfTurn,
                }),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-5),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::MayDeployFromHandOrGraveyardAtMost {
                filter: SearchFilter::Any,
                maximum_mana_value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                counters: (CounterKind::PlusOne, 2),
            }],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
