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
        condition: TriggerCondition::LANDFALL,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::Untap(Subject::Targets),
                Instruction::may(1),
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
