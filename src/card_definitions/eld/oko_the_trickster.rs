const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};
const TEN: ResolvedStatValue = ResolvedStatValue::Stat(StatValue::Fixed(10));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::creature_you_control(),
                min: 0,
                max: 1,
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::creature_you_control()),
            program: &[
                Instruction::CopyTargetOntoSourceUntilEnd(&CopyExceptions::NONE),
                Instruction::PreventDamageToSourceThisTurn,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::SetPermanentGroupBaseStats {
                    filters: &[BattlefieldFilter::YOUR_CREATURE],
                    exclude_source: false,
                    power: Some(TEN),
                    toughness: Some(TEN),
                },
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
