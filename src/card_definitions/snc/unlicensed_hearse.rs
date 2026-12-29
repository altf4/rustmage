const EXILED: StatExpr = StatExpr {
    value: StatValue::LinkedExileCardCount,
    multiplier: 1,
    offset: 0,
};
const SIZE: DynamicStats = DynamicStats {
    power: Some(EXILED),
    toughness: Some(EXILED),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::up_to(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
            ),
            program: &[Instruction::ExileGraveTargetsLinked],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost::ZERO,
            targets: TargetPlan::NONE,
            program: &[Instruction::Crew { minimum: 2 }],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(SIZE)],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 0,
            toughness: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
